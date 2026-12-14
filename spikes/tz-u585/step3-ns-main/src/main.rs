//! TrustZone spike, step 3 (DRAFT, not yet run): async peripherals from the
//! non-secure Embassy image on the B-U585I-IOT02A, secure side owning clocks.
//!
//! Needs the STEP3 secure image (`make -C ../secure STEP=3`): it sets SYSCLK to
//! MSIS 48 MHz (VOS range 1) and makes the clock tree secure-only via
//! RCC_SECCFGR, then releases our pins and routes our IRQs to non-secure.
//! The RCC config below must match it: Embassy's RCC writes to secure bits are
//! ignored, so a mismatch would leave Embassy computing timings for the wrong clock.
//!
//! Checks, each logged as PASS/FAIL:
//! - clock: SECURE_SysclkHz() == 48 MHz and RCC_SECCFGR has the secure bits;
//! - usart: USART1 (ST-LINK VCP, PA9/PA10, 115200) with GPDMA TX and RX: banner,
//!   then echoes lines typed in a terminal;
//! - spi: SPI1 with GPDMA on the Arduino header, SCK PE13 (D13), MISO PE14 (D12),
//!   MOSI PE15 (D11). Needs a jumper D11 to D12; without it the loopback reports FAIL;
//! - exti: B3 (PC13) awaited on EXTI, toggles red LD6 (as in step 2);
//! - ospi: MX25LM51245G on OCTOSPI2 / OCTOSPIM port 2, 1-line SPI mode, GPDMA CH4
//!   (this build: embassy main has the OCTOSPI2 request and picks the port from the pins):
//!   JEDEC ID (expect C2 85 3A) and a 16-byte read at address 0.
//! Plus the step 2 heartbeat (veneer ping, RTT guard) and IWDG safety net.
#![no_std]
#![no_main]

mod diag;
mod periph;

use cortex_m_rt::{exception, ExceptionFrame};
use defmt::{error, info, warn};
use embassy_executor::Spawner;
use embassy_stm32::exti::{self, ExtiInput};
use embassy_stm32::gpio::{Level, Output, Pull, Speed};
use embassy_stm32::mode::Async;
use embassy_stm32::pac;
use embassy_stm32::bind_interrupts;

use embassy_time::{Duration, Instant, Timer};
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(pub struct Irqs {
    EXTI13 => exti::InterruptHandler<embassy_stm32::peripherals::EXTI13>;
    USART1 => embassy_stm32::usart::InterruptHandler<embassy_stm32::peripherals::USART1>;
    GPDMA1_CHANNEL0 => embassy_stm32::dma::InterruptHandler<embassy_stm32::peripherals::GPDMA1_CH0>;
    GPDMA1_CHANNEL1 => embassy_stm32::dma::InterruptHandler<embassy_stm32::peripherals::GPDMA1_CH1>;
    GPDMA1_CHANNEL2 => embassy_stm32::dma::InterruptHandler<embassy_stm32::peripherals::GPDMA1_CH2>;
    GPDMA1_CHANNEL3 => embassy_stm32::dma::InterruptHandler<embassy_stm32::peripherals::GPDMA1_CH3>;
    GPDMA1_CHANNEL4 => embassy_stm32::dma::InterruptHandler<embassy_stm32::peripherals::GPDMA1_CH4>;
});

#[cfg(feature = "nsc")]
extern "C" {
    fn SECURE_GetVersion() -> u32;
    fn SECURE_Ping(x: u32) -> u32;
    fn SECURE_SysclkHz() -> u32;
}

const NS_VTOR: u32 = 0x0810_0000;
const HEARTBEAT: Duration = Duration::from_secs(60);

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    diag::report_previous_run();
    // Debug window: ~2 s at the 4 MHz reset clock before the app gets going.
    cortex_m::asm::delay(8_000_000);

    security_self_check();

    let p = embassy_stm32::init(periph::rcc_config());
    info!("step3: embassy init done (non-secure)");
    #[cfg(feature = "nsc")]
    periph::check_clocks(unsafe { SECURE_SysclkHz() });

    let green = Output::new(p.PH7, Level::High, Speed::Low); // active low: high = off
    let red = Output::new(p.PH6, Level::High, Speed::Low);
    let button = ExtiInput::new_async(p.PC13, p.EXTI13, Pull::None, Irqs);
    diag::start_watchdog();

    spawner.spawn(blink(green).unwrap());
    spawner.spawn(button_task(button, red).unwrap());
    spawner.spawn(heartbeat().unwrap());

    periph::spi_loopback(p.SPI1, p.PE13, p.PE15, p.PE14, p.GPDMA1_CH2, p.GPDMA1_CH3).await;
    periph::ospi_nor(p.OCTOSPI2, p.PF4, p.PF0, p.PF1, p.PI5, p.GPDMA1_CH4).await;
    let uart = periph::uart(p.USART1, p.PA10, p.PA9, p.GPDMA1_CH0, p.GPDMA1_CH1);
    spawner.spawn(periph::uart_echo(uart).unwrap());
    info!("step3: running");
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

#[embassy_executor::task]
async fn blink(mut led: Output<'static>) {
    let mut n: u32 = 0;
    loop {
        diag::rtt_force_nonblocking();
        diag::feed_watchdog();
        diag::set_phase(1, n);
        led.set_low(); // on
        Timer::after_millis(20).await;
        led.set_high(); // off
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
        let (flags, cleared) = diag::rtt_state();
        info!(
            "heartbeat: uptime {} s, secure ping {}, rtt flags {=u32:#x}, blocking mode cleared {} times",
            Instant::now().as_secs(),
            ping,
            flags,
            cleared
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
