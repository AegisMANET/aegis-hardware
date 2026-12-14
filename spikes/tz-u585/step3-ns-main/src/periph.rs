//! Step 3 peripheral checks (DRAFT, not yet run on hardware). See main.rs.

use defmt::{error, info, warn};
use embassy_stm32::mode::Async;
use embassy_stm32::ospi::{self, AddressSize, DummyCycles, MemorySize, MemoryType, Ospi, OspiWidth, TransferConfig};
use embassy_stm32::peripherals::{
    GPDMA1_CH0, GPDMA1_CH1, GPDMA1_CH2, GPDMA1_CH3, GPDMA1_CH4, OCTOSPI2, PA10, PA9, PE13, PE14, PE15, PF0,
    PF1, PF4, PI5, SPI1, USART1,
};
use embassy_stm32::rcc::{MsiAutoCalibration, Msirange, VoltageScale};
use embassy_stm32::spi::{self, Spi};
use embassy_stm32::time::Hertz;
use embassy_stm32::usart::{self, Uart};
use embassy_stm32::{pac, Peri};

use crate::Irqs;

const SYSCLK_HZ: u32 = 48_000_000;

/// Must match ../secure/main.c `clocks_secure_owned()`: MSIS range 0 (48 MHz)
/// as SYSCLK, VOS range 1. MSIK, LSI/RTC and HSI48 stay NS-owned.
pub fn rcc_config() -> embassy_stm32::Config {
    let mut config = embassy_stm32::Config::default();
    config.rcc.msis = Some(Msirange::Range48mhz);
    config.rcc.voltage_range = VoltageScale::Range1;
    // MSI PLL-mode calibration writes RCC_CR bits that MSISEC makes secure-only.
    config.rcc.auto_calibration = MsiAutoCalibration::Disabled;
    config
}

/// The secure image owns the clock tree: check that what it reports matches
/// what Embassy was told, and that RCC_SECCFGR really locks it.
pub fn check_clocks(secure_sysclk_hz: u32) {
    // RCC_SECCFGR is readable from non-secure. MSISEC(2) SYSCLKSEC(5) PRESCSEC(6) PLL1SEC(7).
    let seccfgr = pac::RCC.seccfgr().read().0;
    let want = (1 << 2) | (1 << 5) | (1 << 6) | (1 << 7);
    let ok = secure_sysclk_hz == SYSCLK_HZ && seccfgr & want == want;
    if ok {
        info!("clock: PASS secure SYSCLK={} Hz, RCC_SECCFGR={=u32:#06x}", secure_sysclk_hz, seccfgr);
    } else {
        error!(
            "clock: FAIL secure SYSCLK={} Hz (expect {}), RCC_SECCFGR={=u32:#06x} (expect bits {=u32:#06x})",
            secure_sysclk_hz, SYSCLK_HZ, seccfgr, want
        );
    }
}

pub fn uart(
    peri: Peri<'static, USART1>,
    rx: Peri<'static, PA10>,
    tx: Peri<'static, PA9>,
    tx_dma: Peri<'static, GPDMA1_CH0>,
    rx_dma: Peri<'static, GPDMA1_CH1>,
) -> Uart<'static, Async> {
    Uart::new(peri, tx, rx, tx_dma, rx_dma, Irqs, usart::Config::default()).unwrap()
}

/// USART1 on the ST-LINK VCP at 115200 8N1: banner, then echo each received
/// burst (DMA read until line idle) back, prefixed.
#[embassy_executor::task]
pub async fn uart_echo(uart: Uart<'static, Async>) {
    let (mut tx, mut rx) = uart.split();
    match tx.write(b"\r\naegis step3: USART1 + GPDMA from the non-secure image. Type something.\r\n").await {
        Ok(()) => info!("usart: banner sent (check the VCP terminal)"),
        Err(e) => error!("usart: FAIL banner write: {}", e),
    }
    let mut buf = [0u8; 64];
    loop {
        match rx.read_until_idle(&mut buf).await {
            Ok(n) => {
                info!("usart: received {} bytes: {=[u8]:02x}", n, buf[..n]);
                let _ = tx.write(b"echo: ").await;
                let _ = tx.write(&buf[..n]).await;
                let _ = tx.write(b"\r\n").await;
            }
            Err(e) => warn!("usart: rx error {}", e),
        }
    }
}

/// SPI1 full-duplex DMA transfer of a known pattern. With MOSI (D11) jumpered
/// to MISO (D12) the received bytes equal the sent ones.
pub async fn spi_loopback(
    peri: Peri<'static, SPI1>,
    sck: Peri<'static, PE13>,
    mosi: Peri<'static, PE15>,
    miso: Peri<'static, PE14>,
    tx_dma: Peri<'static, GPDMA1_CH2>,
    rx_dma: Peri<'static, GPDMA1_CH3>,
) {
    let mut config = spi::Config::default();
    config.frequency = Hertz(1_000_000);
    let mut spi = Spi::new(peri, sck, mosi, miso, tx_dma, rx_dma, Irqs, config);
    let mut tx = [0u8; 32];
    for (i, b) in tx.iter_mut().enumerate() {
        *b = (i as u8).wrapping_mul(37) ^ 0xA5;
    }
    let mut rx = [0u8; 32];
    match spi.transfer(&mut rx, &tx).await {
        Ok(()) if rx == tx => info!("spi: PASS 32-byte DMA loopback"),
        Ok(()) => warn!(
            "spi: FAIL loopback mismatch (jumper D11-D12 fitted?) sent {=[u8]:02x} got {=[u8]:02x}",
            tx[..8], rx[..8]
        ),
        Err(e) => error!("spi: FAIL transfer error {}", e),
    }
}

/// MX25LM51245G in its power-up 1-line SPI mode: RDID (0x9F) and READ4B (0x13,
/// 4-byte address) of 16 bytes at 0. Read-only: no write, erase or mode change.
///
/// GPDMA CH4 in this build (embassy main has the OCTOSPI2 DMA request).
pub async fn ospi_nor(
    peri: Peri<'static, OCTOSPI2>,
    sck: Peri<'static, PF4>,
    d0: Peri<'static, PF0>,
    d1: Peri<'static, PF1>,
    nss: Peri<'static, PI5>,
    dma: Peri<'static, GPDMA1_CH4>,
) {
    let mut config = ospi::Config::default();
    config.memory_type = MemoryType::Macronix;
    config.device_size = MemorySize::_64MiB;
    // OCTOSPI kernel clock = SYSCLK 48 MHz; prescaler 3 -> 12 MHz, slow and safe.
    config.clock_prescaler = 3;
    let mut flash: Ospi<'static, OCTOSPI2, Async> = Ospi::new_singlespi(peri, sck, d0, d1, nss, dma, Irqs, config);
    // main selects OCTOSPIM port 2 from the pins (no workaround needed).

    let rdid = TransferConfig {
        iwidth: OspiWidth::SING,
        instruction: Some(0x9F),
        isize: AddressSize::_8Bit,
        dwidth: OspiWidth::SING,
        dummy: DummyCycles::_0,
        ..Default::default()
    };
    let mut id = [0u8; 3];
    match flash.read(&mut id, rdid).await {
        Ok(()) if id == [0xC2, 0x85, 0x3A] => info!("ospi: PASS JEDEC ID {=[u8]:02x} (Macronix MX25LM51245G)", id),
        Ok(()) => warn!(
            "ospi: FAIL JEDEC ID {=[u8]:02x} (expect c2 85 3a); OCTOSPI2 CR={=u32:#010x} DCR1={=u32:#010x} SR={=u32:#010x} CCR={=u32:#010x}",
            id,
            pac::OCTOSPI2.cr().read().0,
            pac::OCTOSPI2.dcr1().read().0,
            pac::OCTOSPI2.sr().read().0,
            pac::OCTOSPI2.ccr().read().0
        ),
        Err(e) => error!("ospi: FAIL RDID error {}", e),
    }

    let read4b = TransferConfig {
        iwidth: OspiWidth::SING,
        instruction: Some(0x13),
        isize: AddressSize::_8Bit,
        adwidth: OspiWidth::SING,
        address: Some(0),
        adsize: AddressSize::_32bit,
        dwidth: OspiWidth::SING,
        dummy: DummyCycles::_0,
        ..Default::default()
    };
    let mut data = [0u8; 16];
    match flash.read(&mut data, read4b).await {
        Ok(()) => info!("ospi: PASS read 16 bytes at 0: {=[u8]:02x}", data),
        Err(e) => error!("ospi: FAIL READ4B error {}", e),
    }
}
