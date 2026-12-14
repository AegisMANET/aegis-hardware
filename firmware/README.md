# firmware

Separate Cargo workspace (Embassy) for the hardware-in-the-loop bench.

- `hil-common` — shared, board-independent library code.
- `hil-node` — `#![no_std]` / `#![no_main]` firmware binary.

Targets **STM32** (Cortex-M, `thumbv7em-none-eabihf`) and **ESP32-S3** (Xtensa, via
`espup`). Nodes are connected to the host `../tools/hil-harness` over **wired**
UART, CAN or SPI links — no RF is used on the bench.

Build it from this directory:

```sh
cargo build --release
```
