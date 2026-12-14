# TrustZone spike: B-U585I-IOT02A

Code for the TrustZone spike in [docs/firmware-platform.md](../../docs/firmware-platform.md)
("TrustZone spike plan"). It covers everything up to and including the first
flashes. Later steps (3 to 6) build on `step2-ns-app`.

| Dir | Plan step | State |
| --- | --- | --- |
| `step0-baseline/` | 0. Embassy baseline, TZEN off | builds |
| `tfm/build-tfm.sh` | 1. Stock TF-M v2.3.1 + its NS regression app | written, needs a run on the Mac |
| `tfm/flash.sh` | 1 and 2. Option bytes and flashing via STM32CubeProgrammer | written |
| `step2-ns-app/` | 2. Embassy as the TF-M non-secure image | builds (TF-M NS layout) |
| `tfm/sign-ns.sh` | 2. Sign the Embassy image for BL2 (MCUboot) | tested with TF-M's dev key |
| `zephyr-fallback/` | fallback | notes only |
| `secure/`, `step2-ns-cmsis/`, `tz.sh` | 2 without TF-M: our own CMSIS-only secure image + Embassy NS | builds (port of `../tz-u5a5`) |
| `step3-ns/` | 3. Async peripherals from NS, secure owns clocks | all checks pass on the board |

## Board facts used

- STM32U585AII6Q (SMPS variant), 2 MB flash, 786 KB SRAM. probe-rs chip name `STM32U585AIIx`.
- LD7 green = PH7, LD6 red = PH6, both active low. User button B3 = PC13.
- ST-LINK V3E: SWD, plus a virtual COM port on USART1 (PA9/PA10). TF-M logs go there at 115200 baud.
- The board ships with TZEN=0.

## 2026-12-11: port of the NUCLEO-U5A5ZJ-Q results

Martin moved step 3 onward to this board for its octal NOR flash and PSRAM.
Everything proven on the Nucleo (`../tz-u5a5`, TZEN=1, 93-minute soak clean)
is ported here; nothing below has run on this board yet.

- `step0-baseline` now uses the vendored embassy-stm32 0.6.0 with the two
  upstream Stop2 fixes (`../tz-u5a5/vendor`, shared, not copied), RAM limited to
  SRAM1 (192 KB), a 2 s busy-wait debug window at boot, the IWDG post-mortem
  (`diag.rs`; both LEDs on = post-mortem recorded, then reset), Stop counters,
  and the RTT guard (puts defmt-rtt back to non-blocking: probe-rs leaves it in
  BLOCK_IF_FULL, which starved the watchdog after ~65 min on the Nucleo).
- `secure/`: our own secure image, CMSIS headers only (Apache-2.0); ST's
  TrustZoneEnabled template (SLA0044) is fetched as reference only.
  `./fetch-cube.sh` once, then `make` (step 2) or `make STEP=3`.
- `step2-ns-cmsis/`: the Nucleo step 2 app (VTOR/TZEN/TT self-check, veneer
  calls, blink/button/heartbeat, IWDG, RTT guard). The TF-M variant stays in
  `step2-ns-app/`.
- `step3-ns/`: draft, see below.
- `tz.sh`: option bytes and flashing for this layout, same guards as the
  Nucleo's plus HDP/WRP/nSWBOOT0/nBOOT0/SRAM/IWDG refusals and SECBOOTADD0
  only 0x180000. Do not mix with `tfm/flash.sh`.

### Memory map (TZEN=1, own secure image)

| Region | Address | Size | Security |
| --- | --- | --- | --- |
| Secure code (bank 1) | 0x0C000000 | 1016 KB | SECWM1 0x00-0x7F |
| NSC veneers | 0x0C0FE000 | 8 KB | IDAU NSC |
| NS code (bank 2) | 0x08100000 | 1 MB | SECWM2 none (PSTRT 0x1 > PEND 0x0) |
| Secure RAM (SRAM1) | 0x30000000 | 64 KB | MPCBB1 default |
| NS RAM (SRAM3) | 0x20040000 | 512 KB | MPCBB3, 32 SECCFGR regs cleared |

Option bytes for tz-on, from ST's B-U585I-IOT02A TrustZoneEnabled README:
TZEN=1, SECWM1_PSTRT=0x0 SECWM1_PEND=0x7F, SECWM2_PSTRT=0x1 SECWM2_PEND=0x0,
SECBOOTADD0=0x180000 (0x0C000000 >> 7). On the Nucleo the TZEN=1 defaults
already had SECBOOTADD0 and SECWM1 right, so only SECWM2 had to change; check
`-ob displ` after each write here too.

NS IRQs (NVIC ITNS): RTC, EXTI13, IWDG, GPDMA1 CH0-15, TIM2, SPI1, USART1,
LPTIM1, OCTOSPI1, OCTOSPI2, PWR_S3WU. NS pins: PA9/PA10 (VCP), PC13 (B3),
PH6/PH7 (LEDs), PE13-15 (SPI1, Arduino D13/D12/D11), NOR flash PF0-4, PF12,
PH9-12, PI5.

### Board facts checked for the port (BSP `b_u585i_iot02a*.h`, BSD-3)

- The MX25LM51245G NOR is on **OCTOSPI2** via OCTOSPIM **port 2** (AF5): CLK PF4,
  DQS PF12, NCS PI5, IO0-3 PF0-3, IO4-7 PH9-12. The 64-Mbit PSRAM is on
  OCTOSPI1 (port 1).
- embassy-stm32 0.6 always programs OCTOSPIM port 1, whatever the instance;
  `step3-ns` re-routes OCTOSPI2 to port 2 after creating the driver. Its chip
  metadata also has no GPDMA request for OCTOSPI2, so the NOR read is blocking.
  Both are upstream candidates.
- LEDs LD6 red PH6, LD7 green PH7 (active low), button B3 PC13, VCP USART1
  PA9/PA10. No spare LED: the post-mortem lights both.

### Step 3 draft (`step3-ns/` with `make -C secure STEP=3`)

The STEP3 secure image sets SYSCLK to MSIS 48 MHz (VOS range 1, 1 wait state,
no PLL) and sets RCC_SECCFGR MSISEC/SYSCLKSEC/PRESCSEC/PLL1SEC, so the NS side
cannot change the clock tree. The NS RCC config matches it (MSIS 48 MHz, range
1, MSI auto-calibration off). Embassy still writes those RCC bits at init; the
writes are ignored, but may raise GTZC illegal-access flags (`tzic_count`),
which is worth recording rather than a failure.

Checks, each logged PASS/FAIL over RTT:

- clock: `SECURE_SysclkHz()` = 48 MHz and RCC_SECCFGR bits set;
- USART1 + GPDMA (CH0 TX, CH1 RX) on the VCP at 115200: banner, then echo;
- SPI1 + GPDMA (CH2/CH3) at 1 MHz: 32-byte loopback. **Needs a jumper from
  Arduino D11 (PE15, MOSI) to D12 (PE14, MISO)**; without it the check reports
  a mismatch and the rest continues;
- EXTI: B3 toggles LD6;
- OSPI: JEDEC ID (expect C2 85 3A) and a 16-byte READ4B at 0, 1-line SPI
  mode at 12 MHz. Read-only: no write, erase or mode change.

```sh
make -C secure STEP=3
(cd step3-ns && cargo build --release)
./tz.sh flash 3
probe-rs attach --chip STM32U585AIIx step3-ns/target/thumbv8m.main-none-eabihf/release/step3-ns
```

### Result on the board (2026-12-11): route A, step 2 soak clean

Found with TZEN=1 and an old Zephyr + TF-M image (`ob/0-as-found.txt`,
`ob/as-found/README.md`). Martin chose to keep TrustZone on: mass erase, then
`-ob SECWM2_PSTRT=0x1 SECWM2_PEND=0x0`, then `-ob SECBOOTADD0=0x180000`, each
followed by `-ob displ` (`ob/1..3`; each diff shows only the written fields).
RDP 0xAA, BOOT_LOCK 0, no HDP/WRP throughout. No TZEN=0 baseline on this chip.

Secure image + `step2-ns-cmsis` booted first time (`ob/step2-log.txt`):
VTOR=0x08100000, TZEN=true, veneers 0x00010000 / 42. Martin confirmed the
LEDs and button. Soak (`ob/step2-soak.txt`): 5521 s, 93 secure pings,
`tzic_count` 0, `ewi_fired` 0, RCC_CSR 0x4400, RTT buffer wrapped with the
app still running.

### Step 3 result on the board (2026-12-11): all checks PASS

`ob/step3-log.txt`. With the STEP3 secure image (SYSCLK MSIS 48 MHz, clock
tree secure via RCC_SECCFGR=0xE4) and the D11-D12 jumper:
clock PASS, SPI1 + GPDMA 32-byte loopback PASS, MX25LM51245G JEDEC ID
C2 85 3A PASS, 16-byte read at 0 (erased: all FF), USART1 + GPDMA banner and
echo over the ST-LINK VCP PASS, `tzic_count` 0. Three fixes were needed:

1. **Embassy RCC init hung** waiting for MSISRDY: with MSISEC set, non-secure
   reads of the MSI bits in RCC_CR/ICSCR1 return 0 (writes are ignored, and
   GTZC does not flag them). The vendored embassy-stm32 now skips MSIS/MSIK
   setup when RCC_SECCFGR.MSISEC is set and trusts the config
   (`../tz-u5a5/vendor/embassy-stm32-0.6.0/src/rcc/u5.rs`, `msi_secure`).
2. **DMA receive buffers stayed zero**: GTZC MPCBB3 PRIVCFGR resets to all
   ones (privileged only) and GPDMA channels are unprivileged, so DMA writes
   to SRAM3 were dropped silently (TX from flash worked). The secure image
   now clears MPCBB3 PRIVCFGR along with SECCFGR. The Nucleo image has the
   same latent issue (it never did DMA receive).
3. **OSPI read zeros**: embassy routed OCTOSPI2 to port 1 while port 2 kept
   its reset routing (also OCTOSPI2), so both ports took OCTOSPI2's signals.
   `route_octospi2_to_port2()` now puts P1CR back to its reset value
   (OCTOSPI1). An earlier attempt to write P1CR=0 did not read back as 0;
   not investigated.

### Step 3 against embassy main (2026-12-11, `step3-ns-main/`)

Same app built against Martin's fork of embassy-rs/embassy (`~/pe/aegis/embassy`,
main at 8b3dfe71a plus local branch `stm32-u5-secure-owned-msi`). Main already
picks the OCTOSPIM port from the pins and has the OCTOSPI2 GPDMA request, so
this build drops the workaround and reads the NOR with DMA. Main's U5 RCC
init hung too (its new "safe default" switch to HSI waits on SWS, which a
non-secure image reads as 0 once SYSCLKSEC is set); the branch skips every
secure-owned part of the clock tree. All checks pass (`ob/step3-main-log.txt`).
Not pushed; a PR is Martin's call.

## One-time setup on macOS

```sh
# Rust: the toolchain file here pulls stable + thumbv8m.main-none-eabihf automatically.
curl --proto '=https' --tlsv1.2 -LsSf \
  https://github.com/probe-rs/probe-rs/releases/latest/download/probe-rs-tools-installer.sh | sh

# TF-M build deps (step 1 onward). Use Arm's toolchain, not Homebrew's plain arm-none-eabi-gcc.
brew install cmake ninja python@3.12
brew install --cask gcc-arm-embedded

# STM32CubeProgrammer (st.com, free account) for option bytes and TF-M flashing. Then:
export PATH="/Applications/STMicroelectronics/STM32Cube/STM32CubeProgrammer/STM32CubeProgrammer.app/Contents/MacOs/bin:$PATH"
```

If probe-rs or CubeProgrammer complains about ST-LINK firmware, update it from
CubeProgrammer's "Firmware upgrade" button.

## Step 0: Embassy baseline (TZEN off). This is the first flash.

```sh
cd spikes/tz-u585/step0-baseline
probe-rs list                      # the ST-LINK V3 should show up
cargo run --release                # flash + stream defmt over RTT
```

Expect something like this:

```
regulator: SMPS
option bytes: TZEN=false RDP=level 0 SWAP_BANK=false DUALBANK=true
step0: running; idle time is spent in Stop2
blink 10
button: level=...
```

Pass means it runs: the green LED blinks, the button toggles red and logs. If the
option-byte line says `TZEN=true`, stop: the board has TrustZone state from an
earlier run, and turning it off erases flash (`./tz.sh tz-off`, only with an explicit OK).

**Stop2 current.** Debug-in-stop is on by default so RTT keeps working, which
inflates the current. For the reference figure:

```sh
cargo run --release --features measure   # logs stop once it sleeps; LED flashes 20 ms every 5 s
```

Unplug the debugger session (Ctrl-C, then power-cycle so the debug domain
resets) and measure on the board's IDD jumper (see UM2839) between flashes.
Record the figure here. It's the baseline for step 5.

## Step 1: stock TF-M (TrustZone on)

```sh
cd spikes/tz-u585
tfm/build-tfm.sh                   # clones TF-M + tf-m-tests v2.3.1 into tfm/src, builds into tfm/out
tfm/flash.sh status                # read-only look at option bytes
tfm/flash.sh tz-on                 # !! TZEN=1 and full flash erase (asks you to type ERASE)
tfm/flash.sh stock                 # BL2 + TF-M + stock NS regression app
screen /dev/cu.usbmodem* 115200    # or: tio /dev/cu.usbmodem*  (Ctrl-A K to quit screen)
```

> **Option bytes warning.** `tz-on` sets TZEN=1 and erases the whole flash.
> Going back to TZEN=0 (for step 0, or any plain Embassy work) needs
> `tfm/flash.sh tz-off`. That does an RDP regression (level 0 to 1 to 0),
> which also erases the whole flash. The build script refuses to build if TF-M's
> BL2 config would set RDP above level 0 or set BOOT_LOCK, because BL2 writes
> option bytes itself at boot and RDP level 2 is permanent.

Pass means BL2 and TF-M boot banners appear on the VCP, then the NS regression
suites (crypto, ITS, PS, attestation, platform, FWU) report PASSED.

## Step 2: Embassy as the non-secure image

```sh
cd spikes/tz-u585
tfm/check-ns-layout.sh             # TF-M's NS region vs step2-ns-app/memory.x
(cd step2-ns-app && cargo build --release)
tfm/sign-ns.sh step2-ns-app/target/thumbv8m.main-none-eabihf/release/step2-ns-app
tfm/flash.sh ns step2-ns-app/target/thumbv8m.main-none-eabihf/release/step2-ns-app_signed.bin
probe-rs attach --chip STM32U585AIIx step2-ns-app/target/thumbv8m.main-none-eabihf/release/step2-ns-app
```

Keep the VCP open too. TF-M's secure log shows BL2 validating the image and
jumping to NS, and any SecureFault.

With the PSA veneer smoke test (one `psa_framework_version()` call through the
CMSE veneer, linked against TF-M's exported `api_ns`):

```sh
(cd step2-ns-app && TFM_API_NS=$PWD/../tfm/out/build_s/api_ns cargo build --release --features psa-smoke)
```

Pass means the green LED toggles, `heartbeat: up N min` reaches 60 and no
HardFault is logged (RTT) and no SecureFault (VCP). The boot log line
`VTOR_NS=0x080e0400 ... TT=...` confirms we run from the NS image.

Known unknowns for step 2, to watch:

- `embassy_stm32::init` writes RCC/PWR from the NS side. TF-M on this port
  leaves clocks at reset defaults (MSIS 4 MHz) and doesn't secure RCC or PWR,
  so it should be benign. If TF-M's VCP output turns to garbage after NS
  starts, Embassy changed a clock the secure UART uses. Owning clocks properly
  is step 3.
- The time driver is TIM2. TF-M routes every IRQ it doesn't own to NS.
- Flashing uses CubeProgrammer, not probe-rs, while TZEN=1. probe-rs is only
  used to attach for RTT.

## Layout reference (TF-M v2.3.1, stm/b_u585i_iot02a)

| Region | Address | Size |
| --- | --- | --- |
| BL2 | 0x0C014000 (S) | 136 KB |
| Secure image slot | 0x0C060000 (S) | 512 KB |
| NS image slot (header 0x400) | 0x080E0000 | 1 MB |
| NS code (`memory.x` FLASH) | 0x080E0400 | 0xFDC00 |
| NS RAM (`memory.x` RAM) | 0x20000000 | 128 KB |
| Secondary slots | external OCTOSPI NOR (0x70000000) | |

## Export control

Nothing new here. TF-M and its PSA crypto are publicly available open source
(mass-market crypto under EAR 5D002 with the publicly-available/TSU treatment).
This is experiment code, not production firmware.
