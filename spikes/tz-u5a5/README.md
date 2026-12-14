# TrustZone spike: NUCLEO-U5A5ZJ-Q

Same spike plan as `../tz-u585` ([docs/firmware-platform.md](../../docs/firmware-platform.md)), moved
to the NUCLEO-U5A5ZJ-Q because it carries the reference node's MCU family
(STM32U5A5, SMPS variant).

## Board facts

- STM32U5A5ZJT6Q: 4 MB flash in 2 banks, 2.5 MB SRAM (SRAM1/2/3/5 contiguous from 0x20000000), SMPS fitted.
  `memory.x` uses SRAM1 only (768 KB): SRAM5 is not clocked out of reset.
- probe-rs chip name `STM32U5A5ZJ`.
- LD1 green = PC7, LD2 blue = PB7, LD3 red = PG2 (VDDIO2 domain), all active high. User button B1 = PC13, active high.
- ST-LINK V3EC: SWD plus a virtual COM port on USART1 (PA9/PA10).

## Step 0: Embassy baseline (TZEN off). This is the first flash. It does not touch option bytes.

```sh
cd spikes/tz-u5a5/step0-baseline
probe-rs list
cargo run --release
```

Expect `regulator: SMPS`, `option bytes: TZEN=false RDP=level 0 ...`, the green
LED blinking, and the user button toggling the red LED with a log line.
If it reports `TZEN=true`, the board was left with TrustZone on; stop there.

Stop2 reference current: `cargo run --release --features measure`, then
power-cycle without a debug session and measure on the board's IDD jumper
(see UM2861).

Diagnostic features: `nostop` (embassy `low-power-debug-with-sleep`: WFI
only), `nosmps` (stay on the LDO), `lse` (RTC from the LSE crystal) and
`stopcheck` (after 20 blinks, reset once so the next boot logs the Stop
statistics).

Safety net in every non-`measure` build: IWDG, 4 s timeout, fed by the blink
task (IWDG_STOP=1 on this board, so it runs in Stop). Its early-wakeup
interrupt at 2 s records PC/LR/xPSR and RTC, TIM2, PWR, EXTI, NVIC state in a
`.uninit` record, lights blue LD2, and the next boot logs it. A hang therefore
resets the board instead of needing a USB replug.

### embassy-stm32 is vendored and patched

`step0-baseline` builds against `../vendor/embassy-stm32-0.6.0` via
`[patch.crates-io]`: crates.io 0.6.0 plus two upstream fixes backported into
`src/low_power.rs`, and a local `low_power::stop_stats()` counter. See
`vendor/README.md`. Drop the vendored copy once an embassy-stm32 release after
0.6.0 contains embassy-rs/embassy 84d5b2c55 and bbe95325f.

### Findings (2026-12-11)

- Step 0 passes. With Stop2 enabled: `regulator: SMPS`, `option bytes:
  TZEN=false RDP=level 0 SWAP_BANK=false DUALBANK=true`, LD1 blinks at 1 Hz,
  B1 toggles LD3, LD2 stays off. `stopcheck`: 20 blinks = 44 Stop entries,
  44 wake-ups, 44 exits confirmed by PWR_SR.STOPF. RTT keeps working in Stop2
  (DBGMCU_CR = 0x6).
- Stock embassy-stm32 0.6.0 cannot do Stop2 on the U5:
  1. If the next timer is closer than `min_stop_pause`, `pause_time()` fails
     ("failed to pause time, not entering stop") but `configure_pwr()` still
     sets SLEEPDEEP: Stop with no RTC wake-up, the core never wakes (LD1 stuck
     on, SWD gone). Upstream 84d5b2c55.
  2. On U5, `exit_stop()` does nothing: RCC is not restored and the TIM2 time
     driver is not re-initialised after Stop2; it woke once, then hung with all
     LEDs off. Upstream bbe95325f.
  The "failed to pause time" warning still appears about once a second; with
  the fix it just means that wait uses WFI instead of Stop.
- embassy-stm32 0.6.0's LPTIM time driver does not compile for the U5.
- `memory.x` was first the full 2.5 MB; the stack then sat at the top of SRAM5,
  which is not clocked out of reset. Now SRAM1 only.
- The ST-LINK (FW V3J10M3) does not appear to drive NRST here: connect-under-reset
  does not help once the core is hung in Stop.
- Errata ES0553 2.2.13 (hang entering low-power with prefetch and >= 4 flash
  wait states) does not apply at 4 MHz / 0 WS, but matters if clocks go up.

### Open items

- Stop2 current not yet measured (µA meter at the IDD jumper, `--features
  measure`, no debugger attached).
- Report upstream: nothing to file for the two bugs (fixed on embassy main);
  ask for a 0.6.x release or move to the next release when it ships.
- Button release lag (for step 5): on this board the red LED goes out ~0.5 s
  after B1 is released; on the B-U585 (same code) it reacts at once. The step 2
  images have the same button path on both boards: plain executor (no Stop),
  TIM2 time driver, `wait_for_any_edge` -> 20 ms timer -> toggle, and
  `Pull::None`. So the code doesn't explain it. Only the release is slow, and
  B1 is active high: pressing drives PC13 straight to 3V3, while releasing
  relies on the board's pull-down discharging its filter capacitor. A slow
  falling edge crosses the input threshold late, so EXTI fires late. Not yet
  checked against the MB1549 schematic. If it was seen under step 0 instead,
  Stop2 wake-up plus the RTC wake-up alarm for the 20 ms debounce is the other
  suspect.
  Measure: log `Instant::now()` at the EXTI edge and at the toggle, and poll
  the pin level every 1 ms for 1 s after release; in step 0 and step 2 builds.
  Fix if it's the RC: `Pull::Down` on PC13 (adds the MCU's ~40 kΩ in
  parallel), or trigger on the rising edge only and time the release in
  software. If it's Stop2: keep the debounce wait under `min_stop_pause` or
  use a busy-wait for it.

### Recovering a board that no longer answers SWD

The image waits ~2 s after any reset before anything can enter Stop, and a
hang now trips the watchdog. Run this; if it does not connect within ~10 s,
press RESET (B2) or power-cycle the board (unplug/replug USB). It catches the
window, erases the flash (not the option bytes) and loads an image:

```sh
CLI=$(ls -d /Applications/STM32CubeIDE.app/Contents/Eclipse/plugins/*cubeprogrammer*/tools/bin/STM32_Programmer_CLI | head -1)
until "$CLI" -c port=SWD mode=HOTPLUG freq=100 -e all -w target/thumbv8m.main-none-eabihf/release/step0-baseline -v -rst | grep -q verified; do sleep 0.3; done
probe-rs attach --chip STM32U5A5ZJ target/thumbv8m.main-none-eabihf/release/step0-baseline
```

## TrustZone steps on this board

Upstream TF-M (v2.3.1) and ST's STM32CubeU5 have no TF-M or OEMiRoT port for
the U5A5 Nucleo. Route chosen: a minimal C secure image of our own, modelled on
ST's `Projects/NUCLEO-U5A5ZJ-Q/Templates/TrustZoneEnabled` (STM32CubeU5 v1.9.0),
with Embassy as the non-secure image. A TF-M port to the U5A5 comes later.

Licences: the secure image uses only CMSIS Core and cmsis_device_u5 (Apache-2.0).
ST's template and examples are under SLA0044 (not open source, ST devices only),
so nothing from it is copied here; `secure/fetch-cube.sh` fetches it next to the
drivers for reference only.

### Memory map (TZEN=1)

| Region | Address | Size | Owner |
|---|---|---|---|
| Flash bank 1 (secure alias) | 0x0C000000 | 2 MB - 8 KB | secure image (`secure/secure.ld`) |
| NSC veneers | 0x0C1FE000 | 8 KB | `SECURE_GetVersion` 0x0C1FE000, `SECURE_Ping` 0x0C1FE010 |
| Flash bank 2 (non-secure) | 0x08200000 | 2 MB | `step2-ns-app` (VTOR_NS) |
| SRAM1 (secure alias) | 0x30000000 | 64 KB used | secure data/stack |
| SRAM3 (non-secure) | 0x200D0000 | 832 KB | `step2-ns-app` data, stack, RTT |

Flash split by option bytes (SECWM1 0x00-0xFF secure, SECWM2 none), SRAM3 by
GTZC MPCBB3. The SAU stays disabled with ALLNS=1 (CMSIS template default, as in
ST's template), so the IDAU's default attribution applies.

### What the secure image does (`secure/main.c`)

- Debug window first: `Reset_Handler` sets SP and calls `SystemInit`, which the
  Makefile wraps (`--wrap=SystemInit`, `secure/debug_window.c`) with a ~2 s
  busy-wait at 4 MHz before any SAU/GTZC setup or NS jump, so a debugger can
  always attach after reset. The secure image never touches PA13/PA14, DBGMCU
  or low-power modes.
- `SystemInit` (cmsis_device_u5) applies `secure/partition_stm32u5a5xx.h`:
  SAU/IDAU, NS FPU access, and NVIC ITNS: RTC, EXTI13, IWDG, GPDMA1 ch0-7,
  TIM2, USART1, LPTIM1, PWR_S3WU target non-secure. It resets RCC to MSIS 4 MHz.
- SRAM3 non-secure (MPCBB3, all 52 super-blocks).
- Releases to non-secure: PA9/PA10 (USART1 VCP), PB7 (LD2), PC7 (LD1),
  PC13 (B1), PG2 (LD3). All other pins stay secure.
- GTZC TZIC illegal-access interrupts on; flags kept in secure RAM
  (`tzic_sr`, `tzic_count`).
- SecureFault enabled; HardFault/SecureFault stop at a BKPT.
- Sets VTOR_NS/MSP_NS and jumps to the NS reset handler at 0x08200000.
- Owns nothing else: RCC, PWR, EXTI, RTC, GPDMA, IWDG, TIM2 keep their reset
  security (non-secure). Clocks stay at the reset default.

### Build

```sh
secure/fetch-cube.sh            # once: pinned ST drivers into secure/cube/
make -C secure                  # secure/out/secure.elf + secure_nsclib.o
(cd step2-ns-app && cargo build --release)
```

`step2-ns-app` links `secure/out/secure_nsclib.o` (feature `nsc`, default) and
calls the veneers at boot and in a 60 s heartbeat. It logs a self-check
(VTOR seen from NS = 0x08200000, TZEN=1, TT results). `--features probe-secure`
reads secure flash once at boot, which must fault.

### Board operations (`tz.sh`)

`./tz.sh status` (read-only), `./tz.sh tz-on`, `./tz.sh flash`, `./tz.sh tz-off`.
`tz-on` and `tz-off` erase all flash and ask for a typed `ERASE`. tz-on runs:

```
STM32_Programmer_CLI -c port=SWD mode=UR freq=100 -e all
STM32_Programmer_CLI -c port=SWD mode=UR freq=100 -ob TZEN=1
STM32_Programmer_CLI -c port=SWD mode=UR freq=100 -ob SECWM1_PSTRT=0x0 SECWM1_PEND=0xFF SECWM2_PSTRT=0xFF SECWM2_PEND=0x0 SECBOOTADD0=0x180000
```

tz-off runs `-ob RDP=0xDC` (level 1), then `-ob RDP=0xAA TZEN=0` (regression,
mass erase), per AN5347 and ST's template README. The script refuses any other
RDP value and never touches BOOT_LOCK.

### Step 2 result (2026-12-11): TZEN=1, secure image + Embassy NS image running

Option bytes before/after are in `ob/` (`0-before.txt`, `1-after-tzen.txt`,
`2-after-secwm2.txt`). Sequence actually run, one command at a time, each
followed by `-ob displ`:

1. `-e all` (TZEN=0): both banks read 0xFFFFFFFF.
2. `-ob TZEN=1`: TZEN=1, RDP still 0xAA, BOOT_LOCK=0. The TZEN=1 defaults
   already had SECBOOTADD0=0x180000 (0x0C000000) and SECWM1 0x00-0xFF, so
   these were not rewritten.
3. `-ob SECWM2_PSTRT=0xFF SECWM2_PEND=0x0`: only those two fields changed.
4. `-w secure/out/secure.elf -v` (0x0C000000, veneers at 0x0C1FE000 checked),
   `-w step2-ns-app.elf -v` (0x08200000), `-rst`.

NS log (`probe-rs attach`, see `ob/step2-log.txt`):

```
security: VTOR=0x08200000 (expect 0x08200000) TZEN=true code@0x082004a1 TT=0x000c0000 sp@0x2019ff78 TT=0x000c0000
nsc: SECURE_GetVersion=0x00010000 SECURE_Ping(41)=42
step2: embassy init done (non-secure)
step2: running
heartbeat: uptime 60 s, secure ping 61
```

Secure RAM afterwards: `tzic_count`=0 (no GTZC illegal access), `ping_count`=2.
NSBOOTADD0 shows as 0x100000 (0x08000000): CubeProgrammer takes boot addresses
as address >> 7. One unexplained software reset during the first 2 s window,
most likely probe-rs attaching.

TrustZone is still ON. `./tz.sh tz-off` (RDP 0xDC, then 0xAA with TZEN=0, mass
erase) is ready but has not been run; ST recommends a supply other than the
ST-LINK for the RDP regression.

### Step 2 soak (2026-12-11): 3701 s clean, then an IWDG reset at ~3900 s

Hot-plug samples every 5 min (`ob/step2-soak.txt`), no halts. Through 3701 s
uptime: secure `ping_count` 62, `tzic_count` 0, no HardFault/SecureFault, no
IWDG record, RCC_CSR 0x4400 (no reset flags). Between samples at 3701 s and
~4000 s the board reset: RCC_CSR=0x24004400 (IWDG + PIN; NRST is driven by the
watchdog reset, so PIN is expected), previous run blinks=3900 phase=2,
`ewi_fired`=0. The rebooted run is healthy.

Likely cause (not yet confirmed by a fix): defmt-rtt was left in
BLOCK_IF_FULL mode (up channel flags=0x2) by the host attach. With no host
reading, the 1 KiB buffer fills after ~65 min of heartbeat logs; the next log
call spins inside a critical section, so the blink task stops feeding the
watchdog and the EWI interrupt cannot run, which matches `ewi_fired`=0.
Candidate fixes: force non-blocking RTT in the NS app at boot, or keep a host
attached during soaks.

### Step 2 soak 2 (2026-12-11): RTT guard, 5577 s clean

The NS app now puts the defmt-rtt up channel back to non-blocking
(`flags` mode bits 2 -> 1, offset 0x2C in `_SEGGER_RTT`) once a second from the
blink task, and logs the flags plus how often it had to clear them in each
heartbeat. Only the NS image was reflashed; secure image and option bytes
unchanged. Log: `ob/step2-soak2.txt`.

- probe-rs attach (default mode) set the channel to blocking; the first
  heartbeat shows `rtt flags 0x1, blocking mode cleared 1 times`.
- End read at 5577 s uptime: secure `ping_count` 93 (92 heartbeats + 1 at
  boot), `tzic_count` 0, `ewi_fired` 0, RCC_CSR 0x4400 (no reset flags), RTT
  flags 0x1. Soak 1 reset at ~3900 s; this run went past it.
- At that read the RTT buffer held 881 of 1024 bytes. A second read-only
  hot-plug read at 7509 s showed the buffer had filled and wrapped (1607 bytes
  written since the host stopped reading) with the app still running: ping 126,
  `tzic_count` 0, `ewi_fired` 0, RCC_CSR 0x4400, guard count 1, flags 0x1. So
  the soak 1 reset is explained and fixed.
