//! TrustZone spike, step 2: Embassy as the TF-M non-secure image.
//!
//! Boot chain: BL2 (MCUboot) -> TF-M SPE -> this image at NS_CODE_START.
//! TF-M has already set up SAU, GTZC, NVIC ITNS (all IRQs to NS except its own),
//! all GPIO pins non-secure, and VTOR_NS. Clocks are the reset default (MSIS
//! 4 MHz) on this TF-M port, so Embassy's default RCC config is a near no-op.
//!
//! Pass (from the spike plan): async timers and defmt work, no SecureFault or
//! HardFault for 1 hour. The heartbeat log prints uptime so the hour is easy to read.
#![no_std]
#![no_main]

use cortex_m_rt::{exception, ExceptionFrame};
use defmt::{error, info};
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::{Duration, Instant, Ticker, Timer};
use {defmt_rtt as _, panic_probe as _};

#[cfg(feature = "psa-smoke")]
unsafe extern "C" {
    /// From TF-M interface/src/tfm_tz_psa_ns_api.c; goes through the CMSE veneer.
    fn psa_framework_version() -> u32;
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    report_security_state();

    let p = embassy_stm32::init(embassy_stm32::Config::default());
    info!("step2: embassy_stm32::init done from the non-secure world");

    #[cfg(feature = "psa-smoke")]
    {
        let v = unsafe { psa_framework_version() };
        info!("PSA framework version: {}.{}", v >> 8, v & 0xff);
    }

    let green = Output::new(p.PH7, Level::High, Speed::Low);
    spawner.spawn(blink(green).unwrap());

    let start = Instant::now();
    let mut ticker = Ticker::every(Duration::from_secs(60));
    loop {
        ticker.next().await;
        info!("heartbeat: up {} min", start.elapsed().as_secs() / 60);
    }
}

#[embassy_executor::task]
async fn blink(mut led: Output<'static>) {
    loop {
        led.toggle();
        Timer::after_millis(500).await;
    }
}

/// Sanity checks that we really are the non-secure image.
fn report_security_state() {
    // SCB.VTOR as seen from NS is VTOR_NS.
    let vtor = unsafe { (*cortex_m::peripheral::SCB::PTR).vtor.read() };
    // CMSE TT instruction: is our own code address secure? (Should be false.)
    let here = report_security_state as fn() as usize as u32;
    let tt: u32;
    unsafe { core::arch::asm!("tt {0}, {1}", out(reg) tt, in(reg) here) };
    info!("VTOR_NS={=u32:#010x} pc={=u32:#010x} TT={=u32:#010x}", vtor, here, tt);
}

#[exception]
unsafe fn HardFault(ef: &ExceptionFrame) -> ! {
    // A SecureFault is taken in the secure world; TF-M logs it on USART1 (VCP).
    // Bus/MemManage/Usage faults escalated to HardFault land here.
    let scb = &*cortex_m::peripheral::SCB::PTR;
    error!(
        "HardFault pc={=u32:#010x} lr={=u32:#010x} HFSR={=u32:#010x} CFSR={=u32:#010x}",
        ef.pc(),
        ef.lr(),
        scb.hfsr.read(),
        scb.cfsr.read()
    );
    loop {
        cortex_m::asm::bkpt();
    }
}
