//! # hil-node
//!
//! Hardware-in-the-loop firmware node. Talks to the host `hil-harness` over a
//! wired UART/CAN/SPI link.
#![no_std]
#![no_main]

use embassy_executor::Spawner;
use panic_halt as _;
// Placeholder: keep declared dependencies linked until real code uses them.
use cortex_m as _;
use cortex_m_rt as _;
use hil_common as _;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {}
