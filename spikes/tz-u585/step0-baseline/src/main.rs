//! TrustZone spike, step 0: Embassy baseline on the B-U585I-IOT02A, TZEN off.
//! Ported from ../../tz-u5a5/step0-baseline (vendored embassy-stm32 with the
//! Stop2 fixes, 2 s debug window, IWDG post-mortem, RTT guard, Stop counters).
//!
//! Proves the toolchain, probe-rs and the `stm32u585ai` chip feature, and gives
//! a reference Stop2 current for step 5.
//!
//! - Logs the option-byte state (TZEN, RDP, bank swap) at boot so we know the
//!   board is in the expected state before step 1 changes it.
//! - Green LED (LD7, PH7, active low) blinks from an async timer.
//! - User button (B3, PC13) is awaited on EXTI (any edge) and toggles the red LED (LD6, PH6, active low).
//! - Both LEDs on and the blinking stopped: the watchdog post-mortem fired (reset follows).
//! - The STM32 low-power executor drops into Stop2 between timer events; the
//!   RTC wakes it.
//!
//! Build with `--features measure` for the current measurement: debug clocks
//! are released in Stop and the LED duty cycle is tiny.
#![no_std]
#![no_main]

use defmt::{info, warn};
use embassy_executor::Spawner;
use embassy_stm32::exti::{self, ExtiInput};
use embassy_stm32::mode::Async;
use embassy_stm32::gpio::{Level, Output, Pull, Speed};
use embassy_stm32::pac;
use embassy_stm32::{bind_interrupts, interrupt};
use embassy_time::{Duration, Timer};
use {defmt_rtt as _, panic_probe as _};

#[cfg(not(feature = "measure"))]
mod diag;

bind_interrupts!(struct Irqs {
    EXTI13 => exti::InterruptHandler<interrupt::typelevel::EXTI13>;
});

#[cfg(not(feature = "measure"))]
const BLINK_PERIOD: Duration = Duration::from_millis(1000);
#[cfg(feature = "measure")]
const BLINK_PERIOD: Duration = Duration::from_secs(5);
const BLINK_ON: Duration = Duration::from_millis(20);

#[embassy_executor::main(executor = "embassy_stm32::executor::Executor", entry = "cortex_m_rt::entry")]
async fn main(spawner: Spawner) {
    // Debug window: ~2 s busy-wait at the 4 MHz reset clock before anything can
    // enter Stop, so a debugger can always attach after reset.
    #[cfg(not(feature = "measure"))]
    {
        diag::report_previous_run();
        cortex_m::asm::delay(8_000_000);
    }
    info!("boot: before embassy init");

    let mut config = embassy_stm32::Config::default();
    // Default clocks (MSIS 4 MHz) are plenty for the baseline and keep run current low.
    // Waits shorter than this use plain WFI sleep instead of Stop. (Needs the
    // vendored embassy-stm32 fix; stock 0.6.0 entered Stop with no wake-up here.)
    config.min_stop_pause = Duration::from_millis(10);
    // With debug-in-stop enabled, RTT keeps working but Stop2 current is far higher.
    config.enable_debug_during_sleep = !cfg!(feature = "measure");
    // Diagnostic: clock the RTC (Stop wake-up timer) from the 32.768 kHz LSE crystal instead of LSI.
    #[cfg(feature = "lse")]
    {
        config.rcc.ls = embassy_stm32::rcc::LsConfig::default_lse();
    }
    let p = embassy_stm32::init(config);
    info!("boot: embassy init done");

    #[cfg(not(feature = "nosmps"))]
    use_smps();
    report_option_bytes();

    let green = Output::new(p.PH7, Level::High, Speed::Low); // active low: high = off
    let red = Output::new(p.PH6, Level::High, Speed::Low);
    let button = ExtiInput::new(p.PC13, p.EXTI13, Pull::None, Irqs);
    #[cfg(not(feature = "measure"))]
    diag::start_watchdog();

    spawner.spawn(blink(green).unwrap());
    spawner.spawn(button_task(button, red).unwrap());

    info!("step0: running; idle time is spent in Stop2");
}

#[allow(dead_code)]
/// The U585AII6Q ("Q" = SMPS) has the SMPS fitted, as does the reference node;
/// switch the core regulator from LDO to SMPS so the Stop2 figure is representative.
fn use_smps() {
    let pwr = pac::PWR;
    pwr.cr3().modify(|w| w.set_regsel(pac::pwr::vals::Regsel::SMPS));
    let mut spins = 0u32;
    while pwr.svmsr().read().regs() != pac::pwr::vals::Regsel::SMPS {
        spins += 1;
        if spins > 1_000_000 {
            warn!("SMPS did not engage; staying on LDO");
            return;
        }
    }
    info!("regulator: SMPS");
}

fn report_option_bytes() {
    let optr = pac::FLASH.optr().read();
    let rdp = match optr.rdp().to_bits() {
        0xAA => "0",
        0x55 => "0.5",
        0xCC => "2",
        _ => "1",
    };
    info!(
        "option bytes: TZEN={} RDP=level {} SWAP_BANK={} DUALBANK={}",
        optr.tzen(),
        rdp,
        optr.swap_bank(),
        optr.dualbank()
    );
    if optr.tzen() {
        warn!("TZEN is set: this image expects TrustZone off (TZ rollback needs an RDP regression, which erases flash)");
    }
}

#[embassy_executor::task]
async fn blink(mut led: Output<'static>) {
    let mut n: u32 = 0;
    loop {
        #[cfg(not(feature = "measure"))]
        {
            diag::rtt_force_nonblocking();
            diag::feed_watchdog();
            diag::set_phase(1, n);
        }
        led.set_low(); // on
        Timer::after(BLINK_ON).await;
        led.set_high(); // off
        n = n.wrapping_add(1);
        #[cfg(not(feature = "measure"))]
        diag::set_phase(2, n);
        #[cfg(feature = "stopcheck")]
        diag::stopcheck(n, 20);
        if n.is_multiple_of(10) {
            #[cfg(not(feature = "measure"))]
            {
                let (flags, cleared) = diag::rtt_state();
                info!("blink {} (rtt flags {=u32:#x}, blocking cleared {})", n, flags, cleared);
            }
            #[cfg(feature = "measure")]
            info!("blink {}", n);
        }
        Timer::after(BLINK_PERIOD - BLINK_ON).await;
    }
}

#[embassy_executor::task]
async fn button_task(mut button: ExtiInput<'static, Async>, mut led: Output<'static>) {
    loop {
        button.wait_for_any_edge().await;
        // Debounce, then report the settled level.
        Timer::after_millis(20).await;
        #[cfg(not(feature = "measure"))]
        diag::note_button();
        info!("button: level={}", button.is_high());
        led.toggle();
    }
}
