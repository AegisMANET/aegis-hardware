# Firmware platform check: Embassy vs Zephyr

Martin Calsyn, 2026-12-09

## Verdict

**Stay with Rust on Embassy.** Nothing found overturns it. Two parts of the earlier recommendation need correcting, and neither changes the outcome:

- Zephyr is not as empty on our parts as we said. It has a CC1200 driver (IEEE 802.15.4g only), an upstream LR1121 binding, and Semtech's own out-of-tree `usp_zephyr` module covers LR20xx, LR11xx and SX126x. It also has a full USB-C PD sink stack on the STM32 UCPD, and a working TF-M secure/non-secure split on the STM32U5.
- Rust is further along than we said on radios: there is an active, async, MIT-licensed `lr2021` crate.

The deciding facts: the hard drivers (CC1200 in general-purpose packet mode, SPI NAND with bad-block management, our own PA/T-R control) have to be written on either platform. Zephyr's Rust support is application-level only (an external module, limited targets), so choosing Zephyr in practice means C for the drivers. The real weak spot for Rust is TrustZone, and it has a workable answer (see below).

## STM32U5A5 peripheral coverage in embassy-stm32

Checked against the embassy-stm32 0.6.0 source (released 2026-03-20; most users track git, and embassy-usb 0.7.0 shipped 2026-12-07, so the project is active).

| Peripheral | Status | Notes |
| --- | --- | --- |
| Chip feature `stm32u5a5aj` | Present | Our exact package |
| FDCAN | Supported | fdcan driver |
| OCTOSPI (x2) and HSPI | Supported | `ospi` and `hspi` modules; memory-mapped and indirect modes |
| USB OTG HS | Supported | U5 OTG_HS path, embassy-usb device stack |
| UCPD | PHY supported | `ucpd` module covers U5. Policy engine comes from the `usbpd` crate (3.0.0, 2026-10-30: sink, source, DRP, EPR) |
| I2C, SPI, USART/UART/LPUART | Supported | async with DMA (GPDMA) |
| Low power | Partial | executor auto-enters Stop1/Stop2 only. Stop3, Standby and Shutdown with RTC/wake-pin are ours to add |
| Flash, RTC, RNG, ADC, timers, LPTIM, CRC | Supported | |
| AES/SAES/PKA/HASH | Present | modules exist; maturity not checked |
| Bootloader | embassy-boot-stm32 0.8.0 | fine for dev A/B OTA, not a secure boot |
| TrustZone | Minimal | only a `trustzone-secure` feature that switches flash registers to their secure aliases |

## TrustZone in Rust

- Rust compiler: `cmse_nonsecure_entry` and the cmse non-secure-call ABI are **still nightly-only** (tracking issue rust-lang/rust#75835, no stabilization PR). So a Rust *secure* image needs nightly.
- Tooling: tweedegolf's `trustzone-m-tools` (2023) is the only real prior art and is self-described as minimal.
- A Rust *non-secure* app needs nothing special: calls into the secure side go through ordinary C-ABI veneers, and embassy-stm32 already uses the non-secure peripheral addresses.

**Options, recommended first:**

1. **Dev phase:** TZEN off. Plain Embassy, embassy-boot. No cost now.
2. **Production:** C secure side (TF-M or ST's OEMiRoT/STiRoT with MCUboot, both supported on the U5) plus an Embassy non-secure application. Secure services (keys, attestation, crypto, secure storage) are called through the PSA API via a small FFI crate. This is the lowest-risk route and keeps the auditable crypto in mature code.
3. **Later, optional:** Rust secure image on nightly, if a stable cmse ABI lands. Treat as research.

Spike needed: Embassy non-secure app on a NUCLEO-U5A5 or B-U585I-IOT02A under TF-M, with SAU/GTZC peripheral assignment, interrupts routed to non-secure, and the GPDMA working from the non-secure side.

## TrustZone spike plan (B-U585I-IOT02A)

The spike runs on a B-U585I-IOT02A and takes about 8 to 11 working days. The STM32U585 has the same Cortex-M33, SAU and GTZC as the U5A5. It has less memory (2 MB flash, 786 KB SRAM) and lacks HSPI and OTG_HS, and none of that affects TrustZone. TF-M supports this board directly, and so does ST's STM32CubeU5 TF-M application.

Note: turning on TZEN is reversible, but turning it off again needs an RDP regression, which erases the flash. Nothing is lost beyond what we flashed.

| Step | What it proves | Pass | Fail | Days |
| --- | --- | --- | --- | --- |
| 0. Embassy baseline, TZEN off: blinky, defmt over ST-LINK, Stop2 with RTC wake | Toolchain, probe-rs and the U585 chip feature work. Gives a reference Stop2 current | Runs. Stop2 current measured | Doesn't run (fix before going on) | 1 |
| 1. TZEN on, stock TF-M plus its sample non-secure app | The board and TF-M baseline are sound before Rust is involved | Sample app runs, PSA calls return | Stock image fails (board or option-byte setup problem) | 1 |
| 2. Swap in an Embassy non-secure app: TF-M flash and RAM layout in the linker script, non-secure vector table, time driver on a non-secure timer | Embassy can run as a TF-M non-secure image at all | Async timers and defmt work, no SecureFault or HardFault for 1 hour | Faults that can't be fixed by layout or config | 2 |
| 3. Peripherals and interrupts in the non-secure world: GTZC marks GPIO, USART, SPI, OCTOSPI, GPDMA channels and EXTI as non-secure, NVIC ITNS routes the interrupts. Clock setup stays with the secure side, or RCC is opened to non-secure | Embassy drivers work with secure-side clock ownership and non-secure DMA | Async UART and SPI with DMA, an EXTI-driven await, and a read of the on-board OCTOSPI NOR, all from the non-secure side | embassy-stm32 can't run without owning RCC, and no small patch fixes it | 2-3 |
| 4. PSA FFI crate: random, SHA-256, sign and verify, internal trusted storage, attestation token | Rust can use secure services through a thin, safe wrapper | All five calls work from async Rust, keys never leave the secure side | PSA calls unusable from the non-secure side | 2 |
| 5. Low power with TF-M | The executor can reach Stop2 from the non-secure world | Stop2 current within 10% of step 0, wakes on RTC and EXTI | Secure side blocks deep sleep or current is far above baseline | 1-2 |
| 6. Secure boot and update: TF-M BL2 (MCUboot) verifies and swaps a signed Embassy image | The production boot chain works with a Rust app | Signed image boots, tampered image refused, rollback works | Image signing or layout incompatible with our build | 1-2 |

**Decision rule:** if steps 2 to 5 pass, commit to Embassy with a C secure side. If step 2 or 3 is blocked for more than about 5 days with no workaround, or step 5 can't reach Stop2, fall back to Zephyr plus TF-M and link dtn-core through the C ABI. Step 6 failing alone is not a blocker, because MCUboot layouts can be adjusted.

Porting to the U5A5 afterwards means a new chip feature and a new memory map. TrustZone behaviour should carry over unchanged.

## Driver landscape

| Part | Rust | Zephyr |
| --- | --- | --- |
| LR2021 | `lr2021` 0.15.0 (2026-11-28), async, embedded-hal 1.0, MIT. LoRa/BLE/FLRC/FSK/OOK/Z-Wave/LR-FHSS; LoRa marked "partial" | Semtech `usp_zephyr` module (out of tree, v1.2.1), C, Zephyr 4.4 |
| LR11xx | `lr11xx` 0.1.0, `lr1120` 0.5.0 (young) | upstream LR1121 binding; usp_zephyr |
| SX126x | `lora-phy` 3.0.1 (lora-rs; last crates release 2024-07), `sx126x` 0.3.0 | upstream LoRa driver |
| CC1200 | none usable (`ArmlabRadio`, 2022, not embedded) | `ieee802154_cc1200`, 802.15.4g only |
| W25Q (NOR) | `w25q-async` 0.1.1, `w25q` 0.2.9; or embassy OSPI memory-mapped | upstream OSPI NOR driver |
| W25N (SPI NAND) | no driver, no NAND FTL crate | no upstream SPI NAND driver (forks only) |
| Storage on NOR | `sequential-storage` 8.0.2, `ekv` 1.0 | littlefs, NVS |
| USB-PD | `usbpd` 3.0.0 on embassy UCPD | full USB-C stack, UCPD TCPC driver |

## Gap list with rough effort

Effort is focused engineering days, excluding bench debugging on new hardware.

| Gap | Effort | Notes |
| --- | --- | --- |
| CC1200 driver (async, register config from SmartRF exports, packet engine, RSSI/CCA, sniff mode) | 8-12 d | needed on either platform |
| W25N01GV driver over OCTOSPI | 3-5 d | |
| NAND layer: bad-block table, ECC check, wear levelling (Dhara-style FTL port) | 10-15 d | needed on either platform; biggest storage risk |
| LR2021 hardening (wrap crate behind our radio trait, fill LoRa gaps, FEM control) | 3-6 d | possibly upstream fixes |
| PA/T-R/LPF switching and closed-loop power control | 5-8 d | board-specific either way |
| Low-power: Stop3/Standby, wake sources, radio sniff interplay | 4-6 d | |
| USB-PD sink integration (`usbpd` + UCPD, PA enable gating) | 2-4 d | Zephyr would save most of this |
| TrustZone spike (Embassy NS on TF-M) | 8-11 d | then 10-20 d for production secure services |
| am-platform crate, GNSS, sensors, isolated UART glue | 6-10 d | |
| C ABI for dtn-core (cbindgen, header, static lib, one Zephyr sample) | 4-6 d | gives back BSP breadth |

## Risks

1. **TrustZone** (high): nightly-only for Rust secure code; mixing a C secure image with a Rust NS app is unproven for Embassy. Mitigated by the spike and by deferring TZ until after dev boards work.
2. **Embassy release cadence** (medium): crates.io releases lag git by months. Pin a git revision and update deliberately.
3. **Single-maintainer crates** (medium): `lr2021`, `usbpd`, `w25q-async` each have small maintainer bases. Wrap behind our own traits so we can fork.
4. **NAND FTL** (medium): no off-the-shelf Rust code; power-fail safety needs serious testing in the HIL harness.
5. **Certification and audit** (low-medium): Zephyr and TF-M carry more security process history. The C-secure/Rust-NS split keeps that benefit where it matters.
6. **Export control:** nothing here changes the picture. Using TF-M/PSA crypto in this repo is publicly available, mass-market crypto; keep the usual EAR 5D002 / TSU publication notice in mind.

## What would overturn this

- The TF-M + Embassy NS spike fails in a way that can't be fixed in about two weeks. Then the fallback is Zephyr + TF-M with dtn-core linked through the C ABI, which this plan already produces.
- A need for broad third-party board support arrives before the C ABI exists.

## Sources

- embassy-stm32 0.6.0 and lr2021 0.15.0 source from crates.io; usbpd 3.0.0 README
- [Semtech usp_zephyr](https://github.com/Lora-net/usp_zephyr), [Seeed Wio-LR2021 Zephyr guide](https://wiki.seeedstudio.com/wio_lr2021_dev_kit_zephyr_getting_started/)
- [Zephyr Rust support](https://docs.zephyrproject.org/latest/develop/languages/rust/index.html), [zephyr crate embassy module](https://zephyrproject-rtos.github.io/zephyr-lang-rust/nostd/zephyr/embassy/index.html)
- [Zephyr LR1121 binding](https://docs.zephyrproject.org/latest/build/dts/api/bindings/lora/semtech,lr1121.html), [Zephyr CC1200 driver](https://pigweed.googlesource.com/third_party/github/zephyrproject-rtos/zephyr/+/4f07fac5fce6fc536efd09c2126344cbf2bfdde9/drivers/ieee802154/ieee802154_cc1200.c), [Zephyr STM32 UCPD binding](https://docs.zephyrproject.org/latest/build/dts/api/bindings/tcpc/st,stm32-ucpd.html), [Zephyr B-U585I-IOT02A (TF-M ns target)](https://docs.zephyrproject.org/latest/boards/st/b_u585i_iot02a/doc/index.html)
- [rust-lang/rust#75835 cmse_nonsecure_entry](https://github.com/rust-lang/rust/issues/75835), [Tweede golf: TrustZone trials and tribulations](https://tweedegolf.nl/en/blog/85/trustzone-trials-tribulations)
- [ST UM2851 STM32CubeU5 TF-M](https://www.st.com/resource/en/user_manual/um2851-getting-started-with-stm32cubeu5-tfm-application-stmicroelectronics.pdf)
