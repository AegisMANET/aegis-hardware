//! TrustZone spike, step 2: Embassy as the non-secure image on the NUCLEO-U5A5ZJ-Q.
//!
//! Runs only with TZEN=1 and the secure image from `../secure` in bank 1: that
//! image sets SAU/IDAU, makes SRAM3 non-secure, releases our pins, routes our
//! IRQs to non-secure (NVIC ITNS) and jumps to 0x08200000.
//!
//! - Security self-check at boot: VTOR (as seen from here = VTOR_NS), FLASH
//!   OPTR.TZEN, and TT on our own code/stack.
//! - `nsc` (default): calls SECURE_GetVersion/SECURE_Ping through the veneers.
//! - Green LD1 blinks, B1 toggles red LD3, heartbeat log every 60 s.
//! - Same IWDG safety net as step 0 (blue LD2 = post-mortem recorded).
#![no_std]
#![no_main]

mod diag;

use core::sync::atomic::{AtomicU32, Ordering};

use cortex_m_rt::{exception, ExceptionFrame};
use defmt::{error, info, warn};
use embassy_executor::Spawner;
use embassy_stm32::exti::{self, ExtiInput};
use embassy_stm32::gpio::{Level, Output, Pull, Speed};
use embassy_stm32::mode::Async;
use embassy_stm32::pac;
use embassy_stm32::{bind_interrupts, interrupt};
use embassy_time::{Duration, Instant, Timer};
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs {
    EXTI13 => exti::InterruptHandler<interrupt::typelevel::EXTI13>;
});

#[cfg(feature = "nsc")]
extern "C" {
    fn SECURE_GetVersion() -> u32;
    fn SECURE_Ping(x: u32) -> u32;
}

const NS_VTOR: u32 = 0x0820_0000;
const HEARTBEAT: Duration = Duration::from_secs(60);

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    diag::report_previous_run();
    // Debug window: ~2 s at the 4 MHz reset clock before the app gets going.
    cortex_m::asm::delay(8_000_000);

    security_self_check();

    let p = embassy_stm32::init(embassy_stm32::Config::default());
    info!("step2: embassy init done (non-secure)");

    let green = Output::new(p.PC7, Level::Low, Speed::Low);
    let red = Output::new(p.PG2, Level::Low, Speed::Low);
    let button = ExtiInput::new(p.PC13, p.EXTI13, Pull::None, Irqs);
    core::mem::forget(Output::new(p.PB7, Level::Low, Speed::Low)); // blue LD2: post-mortem marker
    diag::start_watchdog();

    spawner.spawn(blink(green).unwrap());
    spawner.spawn(button_task(button, red).unwrap());
    spawner.spawn(heartbeat().unwrap());
    info!("step2: running");
}

fn security_self_check() {
    // SCB.VTOR read from the non-secure state is VTOR_NS.
    let vtor = unsafe { (*cortex_m::peripheral::SCB::PTR).vtor.read() };
    let tzen = pac::FLASH.optr().read().tzen();
    let here = security_self_check as *const () as u32;
    let sp = cortex_m::register::msp::read();
    // TT from the non-secure state: only the MPU fields are valid; the
    // instruction itself only executing proves the Armv8-M Security Extension path.
    let tt_code = tt(here);
    let tt_sp = tt(sp);
    info!(
        "security: VTOR={=u32:#010x} (expect {=u32:#010x}) TZEN={} code@{=u32:#010x} TT={=u32:#010x} sp@{=u32:#010x} TT={=u32:#010x}",
        vtor, NS_VTOR, tzen, here, tt_code, sp, tt_sp
    );
    if vtor != NS_VTOR || !tzen {
        warn!("security: not running as the TZ non-secure image");
    }

    #[cfg(feature = "nsc")]
    unsafe {
        let v = SECURE_GetVersion();
        let r = SECURE_Ping(41);
        info!("nsc: SECURE_GetVersion={=u32:#010x} SECURE_Ping(41)={}", v, r);
    }

    #[cfg(feature = "probe-secure")]
    {
        warn!("probe-secure: reading secure flash at 0x0C000000; this must fault");
        let v = unsafe { core::ptr::read_volatile(0x0C00_0000 as *const u32) };
        error!("probe-secure: read {=u32:#010x}, NO FAULT: isolation is broken", v);
    }
}

fn tt(addr: u32) -> u32 {
    let r: u32;
    unsafe { core::arch::asm!("tt {r}, {a}", r = out(reg) r, a = in(reg) addr, options(nomem, nostack, preserves_flags)) };
    r
}

// defmt-rtt starts non-blocking, but `probe-rs run/attach` switches the up
// channel to BLOCK_IF_FULL. Once the host stops reading, the 1 KiB buffer fills
// and the next log call spins in a critical section: the watchdog stops being
// fed and its EWI cannot run (soak 1: IWDG reset at ~3900 s, ewi_fired=0).
// So the blink task puts the channel back to non-blocking once a second.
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
    unsafe { &*(core::ptr::addr_of!(_SEGGER_RTT).add(RTT_UP_FLAGS_OFFSET) as *const AtomicU32) }
}

fn rtt_force_nonblocking() {
    let flags = rtt_up_flags();
    let f = flags.load(Ordering::Relaxed);
    if f & RTT_MODE_MASK == RTT_MODE_BLOCK_IF_FULL {
        flags.store((f & !RTT_MODE_MASK) | RTT_MODE_NO_BLOCK_TRIM, Ordering::Relaxed);
        RTT_BLOCKING_CLEARED.fetch_add(1, Ordering::Relaxed);
    }
}

#[embassy_executor::task]
async fn blink(mut led: Output<'static>) {
    let mut n: u32 = 0;
    loop {
        rtt_force_nonblocking();
        diag::feed_watchdog();
        diag::set_phase(1, n);
        led.set_high();
        Timer::after_millis(20).await;
        led.set_low();
        n = n.wrapping_add(1);
        diag::set_phase(2, n);
        Timer::after_millis(980).await;
    }
}

#[embassy_executor::task]
async fn button_task(mut button: ExtiInput<'static, Async>, mut led: Output<'static>) {
    loop {
        button.wait_for_any_edge().await;
        Timer::after_millis(20).await;
        diag::note_button();
        info!("button: level={}", button.is_high());
        led.toggle();
    }
}

#[embassy_executor::task]
async fn heartbeat() {
    loop {
        Timer::after(HEARTBEAT).await;
        #[cfg(feature = "nsc")]
        let ping = unsafe { SECURE_Ping(Instant::now().as_secs() as u32) };
        #[cfg(not(feature = "nsc"))]
        let ping = 0u32;
        info!(
            "heartbeat: uptime {} s, secure ping {}, rtt flags {=u32:#x}, blocking mode cleared {} times",
            Instant::now().as_secs(),
            ping,
            rtt_up_flags().load(Ordering::Relaxed),
            RTT_BLOCKING_CLEARED.load(Ordering::Relaxed)
        );
    }
}

#[exception]
unsafe fn HardFault(ef: &ExceptionFrame) -> ! {
    let scb = &*cortex_m::peripheral::SCB::PTR;
    error!(
        "HardFault (non-secure): PC={=u32:#010x} LR={=u32:#010x} xPSR={=u32:#010x} HFSR={=u32:#010x} CFSR={=u32:#010x}",
        ef.pc(),
        ef.lr(),
        ef.xpsr(),
        scb.hfsr.read(),
        scb.cfsr.read()
    );
    // The IWDG resets the board within 4 s.
    loop {
        cortex_m::asm::nop();
    }
}
