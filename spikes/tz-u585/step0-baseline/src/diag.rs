//! Stop2 post-mortem for the B-U585I-IOT02A (step 0 diagnostics; ported from
//! ../../tz-u5a5/step0-baseline, where it found the Stop2 hangs).
//!
//! The debug link is lost while the core sits in Stop2, so a hang there is
//! invisible to the debugger. This module:
//!
//! - starts the IWDG (4 s timeout) with its early-wakeup interrupt (EWI) at
//!   2 s without a refresh; the blink task refreshes it every second;
//! - in the EWI handler, saves the interrupted PC/LR/xPSR and a snapshot of
//!   the RTC, TIM2, PWR, EXTI, NVIC and SCB state into a `.uninit` record that
//!   survives the watchdog reset, and turns both user LEDs (LD6 red, LD7
//!   green) on: this board has no spare LED;
//! - at the next boot, logs that record and the RCC reset flags.
//!
//! IWDG keeps running in Stop only if the IWDG_STOP option bit is 1 (the
//! factory default; logged read-only at boot, option bytes are never written here).
//!
//! Also holds the RTT guard: probe-rs switches the defmt-rtt up channel to
//! BLOCK_IF_FULL, and once nobody reads it the next log call spins in a critical
//! section, starving the watchdog with the EWI masked (tz-u5a5 soak 1).

use core::mem::MaybeUninit;
use core::ptr::{addr_of, addr_of_mut};
use core::sync::atomic::{AtomicU32, Ordering};

use defmt::{info, warn};
use embassy_stm32::pac;

const MAGIC: u32 = 0x5354_3250; // "ST2P"

/// LSI ~32 kHz / 64 = 500 Hz: reload 2000 = 4 s, EWI when the counter reaches 1000 (2 s).
const IWDG_PR_DIV64: u32 = 4;
const IWDG_RELOAD: u32 = 2000;
const IWDG_EWIT: u32 = 1000;

const IWDG_BASE: usize = 0x4000_3000;
const IWDG_KR: *mut u32 = IWDG_BASE as *mut u32;
const IWDG_PR: *mut u32 = (IWDG_BASE + 0x04) as *mut u32;
const IWDG_RLR: *mut u32 = (IWDG_BASE + 0x08) as *mut u32;
const IWDG_SR: *mut u32 = (IWDG_BASE + 0x0C) as *mut u32;
const IWDG_EWCR: *mut u32 = (IWDG_BASE + 0x14) as *mut u32;
const IWDG_IRQN: u16 = 27;

/// DBGMCU_APB1FZR1.DBG_IWDG_STOP: freeze the IWDG while the core is halted by a debugger.
const DBGMCU_APB1FZR1: *mut u32 = 0xE004_4008 as *mut u32;

#[derive(Clone, Copy, Default)]
#[repr(C)]
pub struct Snapshot {
    pub pc: u32,
    pub lr: u32,
    pub xpsr: u32,
    pub scb_scr: u32,
    pub scb_icsr: u32,
    pub pwr_cr1: u32,
    pub pwr_sr: u32,
    pub rcc_cr: u32,
    pub rcc_cfgr1: u32,
    pub rtc_cr: u32,
    pub rtc_sr: u32,
    pub rtc_wutr: u32,
    pub tim2_cr1: u32,
    pub tim2_dier: u32,
    pub tim2_sr: u32,
    pub tim2_cnt: u32,
    pub exti_rpr1: u32,
    pub exti_fpr1: u32,
    pub exti_imr1: u32,
    pub nvic_iser: [u32; 5],
    pub nvic_ispr: [u32; 5],
}

#[repr(C)]
pub struct Crumbs {
    pub magic: u32,
    pub boots: u32,
    /// Last step reached by the blink task: 1 = waiting with LED on, 2 = waiting with LED off.
    pub phase: u32,
    pub blinks: u32,
    pub button_events: u32,
    pub ewi_fired: u32,
    /// embassy Stop statistics at the last blink: entries, wake-ups, STOPF-confirmed exits.
    pub stop_entries: u32,
    pub stop_wakes: u32,
    pub stopf_seen: u32,
    /// Set by the `stopcheck` self-reset so it fires once per power-up.
    pub stopcheck_done: u32,
    pub snap: Snapshot,
}

#[link_section = ".uninit.CRUMBS"]
static mut CRUMBS: MaybeUninit<Crumbs> = MaybeUninit::uninit();

fn crumbs() -> *mut Crumbs {
    addr_of_mut!(CRUMBS) as *mut Crumbs
}

pub fn set_phase(phase: u32, blinks: u32) {
    let (entries, wakes, stopf) = embassy_stm32::low_power::stop_stats();
    unsafe {
        (*crumbs()).phase = phase;
        (*crumbs()).blinks = blinks;
        (*crumbs()).stop_entries = entries;
        (*crumbs()).stop_wakes = wakes;
        (*crumbs()).stopf_seen = stopf;
    }
}

/// `stopcheck` feature: after `after_blinks` blinks, reset once so the next boot
/// can report the Stop statistics over RTT (the debug link is down during Stop2).
#[cfg(feature = "stopcheck")]
pub fn stopcheck(blinks: u32, after_blinks: u32) {
    unsafe {
        if blinks >= after_blinks && (*crumbs()).stopcheck_done == 0 {
            (*crumbs()).stopcheck_done = 1;
            cortex_m::peripheral::SCB::sys_reset();
        }
    }
}

pub fn note_button() {
    unsafe { (*crumbs()).button_events = (*crumbs()).button_events.wrapping_add(1) };
}

/// Log the reset cause and any record left by the previous run, then start a fresh one.
pub fn report_previous_run() {
    let csr = pac::RCC.csr().read().0;
    let c = crumbs();
    let prev_valid = unsafe { (*c).magic == MAGIC };
    info!(
        "reset flags: RCC_CSR={=u32:#010x} (IWDG={} SW={} PIN={} BOR={})",
        csr,
        csr & (1 << 29) != 0,
        csr & (1 << 28) != 0,
        csr & (1 << 26) != 0,
        csr & (1 << 27) != 0
    );
    let stopcheck_done = if prev_valid { unsafe { (*c).stopcheck_done } } else { 0 };
    let boots = if prev_valid {
        let p = unsafe { &*addr_of!(*c) };
        info!(
            "previous run: boots={} phase={} blinks={} buttons={} ewi_fired={}",
            p.boots, p.phase, p.blinks, p.button_events, p.ewi_fired
        );
        info!(
            "previous run: Stop entries={} wake-ups={} STOPF-confirmed={}",
            p.stop_entries, p.stop_wakes, p.stopf_seen
        );
        if p.ewi_fired != 0 {
            let s = &p.snap;
            warn!(
                "post-mortem: PC={=u32:#010x} LR={=u32:#010x} xPSR={=u32:#010x} SCR={=u32:#x} ICSR={=u32:#010x}",
                s.pc, s.lr, s.xpsr, s.scb_scr, s.scb_icsr
            );
            warn!(
                "post-mortem: PWR_CR1={=u32:#010x} PWR_SR={=u32:#010x} RCC_CR={=u32:#010x} RCC_CFGR1={=u32:#010x}",
                s.pwr_cr1, s.pwr_sr, s.rcc_cr, s.rcc_cfgr1
            );
            warn!(
                "post-mortem: RTC_CR={=u32:#010x} RTC_SR={=u32:#010x} RTC_WUTR={=u32:#010x}",
                s.rtc_cr, s.rtc_sr, s.rtc_wutr
            );
            warn!(
                "post-mortem: TIM2 CR1={=u32:#x} DIER={=u32:#x} SR={=u32:#x} CNT={=u32}",
                s.tim2_cr1, s.tim2_dier, s.tim2_sr, s.tim2_cnt
            );
            warn!(
                "post-mortem: EXTI RPR1={=u32:#010x} FPR1={=u32:#010x} IMR1={=u32:#010x}",
                s.exti_rpr1, s.exti_fpr1, s.exti_imr1
            );
            warn!("post-mortem: NVIC ISER={=[?]:#010x}", s.nvic_iser);
            warn!("post-mortem: NVIC ISPR={=[?]:#010x}", s.nvic_ispr);
        }
        p.boots.wrapping_add(1)
    } else {
        info!("previous run: no record (power-on or first boot)");
        1
    };
    // Clear the reset flags so the next boot shows only its own cause.
    pac::RCC.csr().modify(|w| w.0 |= 1 << 23); // RMVF
    unsafe {
        c.write(Crumbs {
            magic: MAGIC,
            boots,
            phase: 0,
            blinks: 0,
            button_events: 0,
            ewi_fired: 0,
            stop_entries: 0,
            stop_wakes: 0,
            stopf_seen: 0,
            stopcheck_done,
            snap: Snapshot::default(),
        });
    }
    let optr = pac::FLASH.optr().read().0;
    info!(
        "IWDG option bits: IWDG_SW={} IWDG_STOP={} (1 = runs in Stop)",
        (optr >> 16) & 1,
        (optr >> 17) & 1
    );
}

/// Start the IWDG with early-wakeup interrupt. Cannot be stopped until the next reset.
pub fn start_watchdog() {
    unsafe {
        DBGMCU_APB1FZR1.write_volatile(DBGMCU_APB1FZR1.read_volatile() | (1 << 12));
        IWDG_KR.write_volatile(0xCCCC); // start (enables LSI)
        IWDG_KR.write_volatile(0x5555); // unlock PR/RLR/EWCR
        IWDG_PR.write_volatile(IWDG_PR_DIV64);
        IWDG_RLR.write_volatile(IWDG_RELOAD);
        IWDG_EWCR.write_volatile((1 << 15) | IWDG_EWIT); // EWIE | EWIT
        let mut spins = 0u32;
        while IWDG_SR.read_volatile() & 0xF != 0 && spins < 1_000_000 {
            spins += 1;
        }
        IWDG_KR.write_volatile(0xAAAA);
        cortex_m::peripheral::NVIC::unmask(Irq(IWDG_IRQN));
    }
    info!("IWDG: 4 s timeout, early-wakeup post-mortem at 2 s");
}

pub fn feed_watchdog() {
    unsafe { IWDG_KR.write_volatile(0xAAAA) };
}

#[derive(Clone, Copy)]
struct Irq(u16);
unsafe impl cortex_m::interrupt::InterruptNumber for Irq {
    fn number(self) -> u16 {
        self.0
    }
}

/// IWDG early-wakeup interrupt: hand the exception frame (MSP at entry) to the recorder.
#[unsafe(naked)]
#[no_mangle]
pub unsafe extern "C" fn IWDG() {
    core::arch::naked_asm!("mrs r0, msp", "b {rec}", rec = sym iwdg_ewi_record);
}

unsafe extern "C" fn iwdg_ewi_record(frame: *const u32) {
    let nvic = &*cortex_m::peripheral::NVIC::PTR;
    let scb = &*cortex_m::peripheral::SCB::PTR;
    let mut iser = [0u32; 5];
    let mut ispr = [0u32; 5];
    for i in 0..5 {
        iser[i] = nvic.iser[i].read();
        ispr[i] = nvic.ispr[i].read();
    }
    let snap = Snapshot {
        pc: frame.add(6).read_volatile(),
        lr: frame.add(5).read_volatile(),
        xpsr: frame.add(7).read_volatile(),
        scb_scr: scb.scr.read(),
        scb_icsr: scb.icsr.read(),
        pwr_cr1: pac::PWR.cr1().read().0,
        pwr_sr: pac::PWR.sr().read().0,
        rcc_cr: pac::RCC.cr().read().0,
        rcc_cfgr1: pac::RCC.cfgr1().read().0,
        rtc_cr: pac::RTC.cr().read().0,
        rtc_sr: pac::RTC.sr().read().0,
        rtc_wutr: pac::RTC.wutr().read().0,
        tim2_cr1: pac::TIM2.cr1().read().0,
        tim2_dier: pac::TIM2.dier().read().0,
        tim2_sr: pac::TIM2.sr().read().0,
        tim2_cnt: pac::TIM2.cnt().read(),
        exti_rpr1: pac::EXTI.rpr(0).read().0,
        exti_fpr1: pac::EXTI.fpr(0).read().0,
        exti_imr1: pac::EXTI.imr(0).read().0,
        nvic_iser: iser,
        nvic_ispr: ispr,
    };
    let c = crumbs();
    if (*c).ewi_fired == 0 {
        (*c).snap = snap;
    }
    (*c).ewi_fired = (*c).ewi_fired.wrapping_add(1);
    // Acknowledge the EWI (keep it enabled); do not refresh: the reset follows in ~2 s.
    IWDG_EWCR.write_volatile(IWDG_EWCR.read_volatile() | (1 << 14));
    // LD6 (PH6) and LD7 (PH7) on (active low): post-mortem captured.
    pac::GPIOH.bsrr().write(|w| {
        w.set_br(6, true);
        w.set_br(7, true);
    });
}

// --- RTT guard -------------------------------------------------------------

extern "C" {
    static _SEGGER_RTT: u8;
}
/// Offset of `up_channel.flags` in the defmt-rtt 1.x control block:
/// id[16] + max_up + max_down + name + buffer + size + write + read.
const RTT_UP_FLAGS_OFFSET: usize = 0x2C;
const RTT_MODE_MASK: u32 = 0b11;
const RTT_MODE_BLOCK_IF_FULL: u32 = 2;
const RTT_MODE_NO_BLOCK_TRIM: u32 = 1;
static RTT_BLOCKING_CLEARED: AtomicU32 = AtomicU32::new(0);

fn rtt_up_flags() -> &'static AtomicU32 {
    unsafe { &*(addr_of!(_SEGGER_RTT).add(RTT_UP_FLAGS_OFFSET) as *const AtomicU32) }
}

/// Put the defmt-rtt up channel back to non-blocking if a host switched it to
/// BLOCK_IF_FULL. Call often (the blink task does, once a second).
pub fn rtt_force_nonblocking() {
    let flags = rtt_up_flags();
    let f = flags.load(Ordering::Relaxed);
    if f & RTT_MODE_MASK == RTT_MODE_BLOCK_IF_FULL {
        flags.store((f & !RTT_MODE_MASK) | RTT_MODE_NO_BLOCK_TRIM, Ordering::Relaxed);
        RTT_BLOCKING_CLEARED.fetch_add(1, Ordering::Relaxed);
    }
}

/// (current up-channel flags, times the guard had to clear blocking mode)
pub fn rtt_state() -> (u32, u32) {
    (
        rtt_up_flags().load(Ordering::Relaxed),
        RTT_BLOCKING_CLEARED.load(Ordering::Relaxed),
    )
}
