# AegisMANET reference node: compute and radio chipsets

Martin Calsyn, 2026-12-09

Recommended core: STM32U5A5 (4 MB flash, 2.5 MB SRAM, -40 to +125 °C) for compute, and two radios: Semtech LR2021 (licence-free bands and LoRa) plus TI CC1200 (2 m and 70 cm amateur). The compute runner-up is STM32U3C5; the LR2021 runner-up is SX1262. The bridge variant adds STM32H573 plus an Ethernet PHY on its own board, so the standard node carries nothing for Ethernet.

## Compute

**Pick: STM32U5A5, 125 °C grade with internal SMPS.** It is the largest-memory STM32 that has TrustZone and a 125 °C grade, plus CAN FD, USB OTG HS with an on-chip PHY, SPI, I2C and DPA-resistant crypto. It is also ST's flagship ultra-low-power Cortex-M33 line. Orderable codes:

- [STM32U5A5AJH3Q](https://www.st.com/en/microcontrollers-microprocessors/stm32u5a5aj.html): TFBGA169, 7x7 mm, 0.5 mm pitch. Most I/O, so this is the reference choice.
- [STM32U5A5QJI3Q](https://www.digikey.co.uk/en/products/detail/stmicroelectronics/STM32U5A5QJI3Q/21700667): UFBGA132, 7x7 mm. Fewer pins, easier escape routing.
- [STM32U5A5ZJY3QTR](https://www.st.com/en/microcontrollers-microprocessors/stm32u5a5zj.html): WLCSP150. Smallest, hardest to assemble and rework.

The 125 °C grade comes only in BGA or WLCSP. Every LQFP U5A5 is the -40 to +85 °C grade, so plan for BGA assembly from the first prototype.

| Part | Core / clock | Flash / SRAM | CAN FD | USB | Ethernet | Run current | Max ambient | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [STM32U5A5](https://www.st.com/en/microcontrollers-microprocessors/stm32u5a5zj.html) | M33, 160 MHz | 4 MB / 2.5 MB | 1 | OTG HS, on-chip PHY | No | about 19 µA/MHz (U5 family) | +125 °C (suffix 3) | **Pick** |
| [STM32U3C5](https://www.st.com/en/microcontrollers-microprocessors/stm32u3c5vi.html) | M33, 96 MHz | 2 MB / 640 KB | 2 | FS | No | 12 to 20 µA/MHz; Stop 3 from 2.1 µA | +105 °C (suffix 7) | **Runner-up** |
| [STM32U5G7 / U5G9](https://www.st.com/en/microcontrollers-microprocessors/stm32u5g7vj.html) | M33, 160 MHz | 4 MB / 3 MB | 1 | OTG HS, on-chip PHY | No | 18.6 µA/MHz | +85 °C; U5G9ZJJ3Q is still Preview | Most memory, wrong temperature grade |
| [STM32H573](https://www.st.com/en/microcontrollers-microprocessors/stm32h573ii.html) | M33, 250 MHz | 2 MB / 640 KB | 2 | FS | Yes, 10/100 | Much higher than U5 | +125 °C (suffix 3) | Bridge variant only |

**Why U5A5 over U3C5.** The U3 uses near-threshold silicon and draws roughly a third less current in run and stop. It also has a second CAN FD and costs less. But it has a quarter of the SRAM and only USB FS. A store-carry-forward node is limited by how much it can hold, and 2.5 MB of SRAM plus 4 MB of flash buys far more bundle buffer and key state. Pick the U3 instead only if battery life matters more than buffer depth, or if two CAN buses become a requirement.

**Ruled out.** STM32WBA has TrustZone but, as far as I know, no CAN FD; please verify that before relying on it. STM32L5 is the older M33 line, with at most 512 KB flash. STM32N6 has almost no internal flash. STM32C5 and G5 are entry-level and motor-control parts, not low-power ones. ST's 2026 launches (STM32A, G5, H7P) add no newer ultra-low-power TrustZone part that beats the U5.

**Rust and Embassy.** embassy-stm32 covers the U5 family, including FDCAN and USB OTG. One risk to check early: whether the U5A5's internal high-speed PHY works in Embassy. A NUCLEO-U5A5ZJ-Q can test it before the board is laid out. Embassy support for the U3 is newer and also needs checking.

## Ethernet bridge variant

**Pick: a separate bridge board built on [STM32H573IIK3Q](https://www.st.com/en/microcontrollers-microprocessors/stm32h573ii.html) with a TI DP83822HF RMII PHY.** The U5 has no Ethernet MAC, so a bridge needs either a different MCU or an external controller. The H573 has a built-in 10/100 MAC, two CAN FD buses, TrustZone and a 125 °C grade, so the bridge meets the same temperature rule. Please verify the DP83822HF's 125 °C rating on its datasheet; I took it from memory. The standard node carries nothing for Ethernet.

The cost is a second MCU target. Both are Cortex-M33 with TrustZone in the same embassy-stm32 crate, and embassy-net has an STM32 Ethernet driver, so dtn-core and most of the firmware is shared. The H573 has only 640 KB of SRAM. A bridge normally has mains power, so it can add PSRAM over OCTOSPI if it needs a deeper buffer.

**Runner-up: the same U5A5 node plus an SPI Ethernet controller on the bridge board.** This keeps one MCU and one firmware image. The catch is temperature: common SPI 10/100 controllers such as the WIZnet W5500 (Embassy driver: embassy-net-wiznet) are rated to +85 °C only. The ADI ADIN1110 (10BASE-T1L, single twisted pair up to about 1.7 km, Embassy driver: embassy-net-adin1110) is rated to +105 °C. Long single-pair runs could suit field sites, but it is not ordinary RJ45 Ethernet.

## Isolated UART ports

**The STM32U5A5 can provide four isolated TTL UARTs alongside everything else, with plenty of pins to spare.** It has [4 USARTs, 2 UARTs and 1 low-power UART](https://www.st.com/en/microcontrollers-microprocessors/stm32u5a5aj.html), and the TFBGA169 package has up to 136 I/Os. Use USART1, USART2, USART3 and UART4 for the four isolated ports, and keep LPUART1 as a debug console that can run in Stop mode.

| Function | Peripheral | Pins (approx.) |
| --- | --- | --- |
| LR2021 | SPI1 + NSS, BUSY, IRQ, reset, RF switch | 9 |
| CC1200 | SPI2 + CS, three GPIOs, reset | 8 |
| SKY66420 FEM control | GPIO | 3 |
| PA chains | 2 DAC (VGG), 4 ADC (forward and reflected), rail enable, 2 T/R drives | 9 |
| CAN FD | FDCAN1 + transceiver standby | 3 |
| USB HS and Type-C | OTG HS, UCPD CC lines, VBUS sense | 5 |
| I2C (sensors, fuel gauge) | I2C1 | 2 |
| Bundle storage flash (quad) | OCTOSPI | 6 |
| Four isolated UARTs | USART1–3, UART4, TX/RX + isolator power enable | 9–12 |
| Debug | LPUART1, SWD + SWO, BOOT0, NRST | 7 |
| LEDs, buttons, spare | GPIO | about 10 |
| **Total** |  | **about 75 of 136** |

The only pinmux care point is to keep FDCAN1 off PA11/PA12, which I believe the USB HS PHY uses on this part. CubeMX will settle that in minutes.

**Isolator pick: TI [ISO7721](https://www.ti.com/product/iso7721), or its pin-compatible successor ISO6421.** It has one forward and one reverse channel (exactly TX plus RX), and is rated -55 to +125 °C, 2.25–5.5 V on each side, 100 Mbps. Use the 8-pin SOIC-wide DWV package for 5 kVrms, or the narrow D package for 3 kVrms. **Runner-up: ADI ADuM1201**, which ADI still produces but now steers new designs to the ADuM321N. It is rated 2.5 kVrms and runs at up to 125 °C, and the WSRZ/WTRZ/WURZ versions are AEC-Q100.

**Isolated-side power.** The default is to take VDD2 from the connector, supplied by the external TTL device. That sets the logic level (3.3 or 5 V) automatically and needs no isolated converter. For devices that cannot supply power, use a TI **[ISOW7721](https://www.ti.com/lit/gpn/isow7721)** footprint option instead. It has the same 1/1 channels plus an integrated isolated DC-DC: up to 110 mA at 5 V, 5 kVrms, -40 to +125 °C. It draws about 74 mA from the node when its converter runs and 0.28 mA with EN low, so firmware should enable it only while the port is in use.

**Listening current.** Each powered ISO7721 draws about 1–2 mA per channel on the node side. Four ports left on would cost about 8–16 mA, more than the LR2021 needs to listen. Put the node-side supply of the isolators behind a load switch, one per port or one shared, and power a port only when something is attached.

## Debug connector and reset

**Use the standard ARM 10-pin Cortex Debug header on 0.05 inch (1.27 mm) pitch, plus a sealed tactile reset switch.** Any J-Link, ST-LINK V3 or probe-rs probe plugs in directly.

| Pin | Signal | STM32U5A5 |
| --- | --- | --- |
| 1 | VTref | 3.3 V MCU rail |
| 2 | SWDIO | PA13 |
| 3, 5, 9 | GND (9 = GND detect) | GND |
| 4 | SWCLK | PA14 |
| 6 | SWO | PB3 |
| 7 | Key (no pin) | none |
| 8 | NC (TDI on JTAG) | none |
| 10 | nRESET | NRST |

- **Connector:** Samtec [FTSH-105-01-F-DV-K](https://www.arrow.com/en/products/ftsh-105-01-f-dv-k/samtec.html) (order the -P-TR pick-and-place variant for JLC), 2x5, 1.27 mm, surface mount, -55 to +125 °C. A Tag-Connect TC2050 footprint beside it is a cheap option for production boards with no connector fitted.
- **Reset switch:** C&K [KSC series](https://ro.mouser.com/ck-ksc-tact-switches) sealed tactile switch, IP67, 6.2 x 6.2 mm, SPST-NO momentary. Choose the gold-contact version, which is rated -40 to +125 °C (silver is only +85 °C) and suits the microamp NRST circuit.
- **NRST circuit:** the switch pulls NRST to ground. The internal pull-up stays, plus 100 nF to ground. Pin 10 of the header ties to the same node.
- **ESD:** a low-capacitance TVS array on SWDIO, SWCLK, SWO and NRST, rated -40 to +125 °C, because the header is exposed during field service.

**Security flag.** An open SWD port bypasses TrustZone: anyone with a probe can read the flash and the keys. Field nodes must close debug before deployment. The options are RDP level 2, which is permanent, or the U5's debug authentication with an OEM key, which allows authorised re-opening. The provisioning flow needs to decide which, before the first nodes ship.

## Bundle storage (QSPI flash)

**Use one 8x6 mm WSON-8 footprint on OCTOSPI1 in quad mode. It accepts Winbond serial flash from 16 MB of NOR up to 512 MB of SPI NAND with no layout change.** The NOR and SPI NAND families share the same WSON-8 pin assignment (CS, IO0–IO3, CLK, VCC, GND). Please check that against both datasheets before layout. Firmware tells them apart by JEDEC ID.

| Part | Type | Capacity | LCSC stock (snapshot) | Notes |
| --- | --- | --- | --- | --- |
| W25Q128JVEIQ | NOR | 16 MB | Not checked | 4 KB erase; simplest firmware |
| [W25Q256JVEIQ](https://www.lcsc.com/product-detail/NOR-FLASH_Winbond-Elec-W25Q256JVEIQ_C97522.html) | NOR | 32 MB | Not checked |  |
| [W25Q512JVEIQ](https://www.lcsc.com/product-detail/nor-flash_winbond-elec-w25q512jveiq_C2986165.html) | NOR | 64 MB | Out of stock |  |
| [W25Q01JVZEIM](https://jlcpcb.com/partdetail/WINBONDELECTRONICS-W25Q01JVZEIM/C6025190) | NOR | 128 MB | Extended; quantity not shown | Largest NOR in this package |
| [W25N01GVZEIG](https://www.lcsc.com/product-detail/NAND-FLASH_Winbond-Elec-W25N01GVZEIG_C88868.html) | SPI NAND | 128 MB | 5,090 | **First-run pick**; on-die ECC |
| [W25N02KVZEIR](https://jlcpcb.com/partdetail/WinbondElec-W25N02KVZEIR/C3010298) | SPI NAND | 256 MB | Extended; quantity not shown | On-die ECC, 60,000 cycles, 10 µA standby |
| [W25N04KVZEIR](https://www.lcsc.com/product-detail/C5342170.html) | SPI NAND | 512 MB | 6 | Largest in this package; thin stock |

All of these are -40 to +85 °C industrial grade. Winbond also makes 105 °C and automotive grades of most of them; check the exact parts when production starts. Quad SPI at 104 MHz gives tens of MB/s, far more than any radio link can fill.

**Alternative: a 24-ball 6x8 mm BGA footprint.** It reaches 256 MB of NOR and allows octal-SPI parts. Neither matters for a node whose radios move kilobytes per second. It would also add a second BGA to assemble, so I don't recommend it.

**What NAND means for dtn-core.** NAND is far cheaper per megabyte, but the flash layer must handle it properly:

- **Bad blocks:** NAND ships with some bad blocks and gains more over its life, so the layer needs a bad-block table.
- **ECC:** the on-die ECC corrects errors, but the layer must read its status and retire blocks that degrade.
- **Wear levelling:** writes must spread across all blocks.
- **Write and erase sizes:** NAND writes whole pages (about 2 KB) and erases large blocks (about 128 KB).
- **Power loss:** writes must survive a cut at any moment.

A log-structured, append-only bundle store fits that naturally, because bundles expire and garbage collection can reclaim whole blocks. Designing the storage trait to cover both NOR and NAND keeps the footprint's full range usable.

**Decision (Martin, 2026-12-09):** W25N01GV for bundle storage, plus a second NOR chip for OTA firmware images.

### Firmware image flash (OTA)

**Pick: Winbond [W25Q128JVSIQ](https://www.lcsc.com/product-detail/C97521.html), 16 MB NOR in SOIC-8 208 mil, on OCTOSPI2 in quad mode.** LCSC had 1,432 in stock at last check. It is rated -40 to +85 °C, and Winbond makes higher-temperature grades. The SOIC package is easy to assemble and probe.

**Sizing.** A firmware image can be at most the U5A5's 4 MB of internal flash, minus the bootloader. The NOR holds:

| Region | Size | Purpose |
| --- | --- | --- |
| DFU slot | 4 MB + one page | Incoming image; after a swap it holds the previous image for rollback |
| Golden image | 4 MB | Known-good recovery image, written at provisioning and never overwritten in the field |
| Spare | about 8 MB | Room for larger images, delta-update scratch space or logs |

**Boot flow.**

1. A new image arrives as a signed DTN bundle, possibly over days and in fragments, and is written to the DFU slot. Ham-band hops carry it signed but unencrypted, like all ham traffic.
2. The application checks the Ed25519 signature over the full image before it marks the update ready. An unsigned or tampered image is never staged.
3. On reset, the bootloader swaps the DFU slot and internal flash. The swap is power-fail safe.
4. The new image runs on trial. It must confirm itself only after it passes its self-test: radios up, mesh reachable, storage mounted.
5. If it does not confirm before the next reset or watchdog timeout, the bootloader swaps back. If both images fail, it restores the golden image.
6. A monotonic version counter in protected storage rejects older signed images, so an attacker cannot downgrade a node to a vulnerable release.

**Bootloader choice.** [embassy-boot](https://embassy.dev/book/dev/bootloader.html) already does steps 2–5: it swaps power-fail safely, verifies Ed25519 signatures and supports a DFU partition in external flash. It is the quickest path for development. It does not use TrustZone, though. Production should run the bootloader and keys in the secure world, with the root public-key hash locked in OTP and secure-area hide protection enabled. That means either ST's MCUboot-based OEMiROT or a TrustZone-aware Rust bootloader. I suggest embassy-boot now and a decision on the secure path before field deployment.

## Clocks, GNSS, RTC and board features

Martin approved all of these on 2026-12-09, except the two LED items marked as proposed.

### TCXOs

| Radio | Frequency | First-run part | Production part |
| --- | --- | --- | --- |
| LR2021 | 32 MHz | Epson [TG2520SMN 32 MHz](https://jlcpcb.com/partdetail/1603681-TG2520SMN_32_0000MECGNNM3/C1512885), ±0.5 ppm, 1.8 V clipped sine, -40 to +85 °C | Same |
| CC1200 | 40 MHz | YXC [OW7EL89CENUYO3YLC-40M](https://www.lcsc.com/product-detail/Temperature-Compensated-Crystal-Oscillators-TCXOs_YXC-OW7EL89CENUYO3YLC-40M_C22434887.html), ±1.5 ppm, 3.3 V, -30 to +85 °C, 505 in stock | A ±0.5 ppm, -40 °C part such as the Abracon ASVTX-13 40 MHz (1.8 V, needs its own small LDO) |

The LR2021 powers its TCXO from its own regulated TCXO supply pin, so the 1.8 V part needs no extra rail. For narrowband FSK at 440 MHz, ±1.5 ppm is about 660 Hz, which AFC can track on the first run. Keep both TCXOs away from the PAs and buck-boost, because temperature gradients pull frequency.

### GNSS

**Pick: u-blox [MAX-M10S](https://www.lcsc.com/product-detail/C4153167.html)**, -40 to +85 °C, 10.1 x 9.7 mm, 931 in stock at LCSC. It tracks at about 9.5 mA, or about 5 mA in power-save mode, at 3.0 V. Its 1 PPS output is accurate to 30 ns RMS ([datasheet](https://content.u-blox.com/sites/default/files/MAX-M10S_DataSheet_UBX-20035208.pdf)).

- **Power:** a load switch from the 3.8 V branch lets firmware turn it fully off.
- **Interface:** LPUART1, freed now that the console runs over USB, plus PPS on a timer capture pin.
- **Backup:** V\_BCKP comes from the always-on rail, not the supercap, because hardware backup draws about 28 µA. That keeps hot starts available as long as any power is present.
- **Software choice:** configuration selects either the internal receiver or NMEA from a companion device on an isolated UART. To accept PPS from a companion as well, give isolated port 1 a TI ISO7731 (two inputs, one output) instead of the ISO7721.

**Antenna: use an active (powered) antenna, with bias that firmware can switch and that is current-limited.** The antenna sits outside an aluminium shell, on a U.FL pigtail and an SMA bulkhead. That path loses roughly 1–3 dB at 1.575 GHz (estimate), and an active antenna's LNA more than makes it up. The MAX-M10S's VCC\_RF output (rated 50 mA) feeds the bias through a series resistor and RF choke, switched by the LNA\_EN pin or a GPIO, with u-blox's antenna-supervisor circuit for open and short detection. With bias off, a passive antenna also works, and the current limit protects against antennas with a DC-shorted element.

### RTC

- **Crystal:** 32.768 kHz on the U5A5's LSE, for example Epson FC-135 (-40 to +85 °C).
- **Backup:** a 0.1 F supercap on VBAT, charged by the U5's VBAT charging feature. At under 1 µA of RTC backup current, it holds time for roughly 2–4 days without power (estimate).
- **Temperature:** many supercaps are rated only -25 to +70 °C. -40 °C parts exist and should be chosen for production.

### Antenna connectors and shielding

**U.FL (Hirose U.FL-R-SMT-1, [in LCSC stock](https://www.lcsc.com/product-detail/C88373.html)), with pigtails to case-mounted SMA connectors.** Six ports, two of them MMCX:

1. LR2021 sub-GHz, via the SKY66420
2. LR2021 2.4 GHz
3. CC1200 2 m, after the PA and filter (MMCX)
4. CC1200 70 cm, after the PA and filter (MMCX)
5. GNSS
6. Wi-Fi/BLE coprocessor, 2.4 GHz (U.FL)

**PA ports use MMCX (decision, Martin, 2026-12-09).** Hirose publishes no power rating for U.FL, and soldered pigtails are fragile. The two 7 W outputs (ports 3 and 4) therefore use surface-mount MMCX jacks with MMCX-to-SMA pigtails. Ports 1, 2, 5 and 6 stay U.FL. Pick an MMCX jack whose datasheet power rating covers 10 W at 450 MHz, with margin.

Each radio section (LR2021 with FEM, CC1200, GNSS) gets a two-piece shield frame and lid. The frame is reflowed, so the lid can come off for tuning.

### CAN

- **Transceiver:** TI [TCAN1044AVDRBRQ1](https://www.lcsc.com/product-detail/can-transceivers_texas-instruments-tcan1044avdrbrq1_C3234119.html), CAN FD, VIO pin for 3.3 V logic, -40 to +125 °C, with its standby pin under firmware control.
- **Switchable termination:** split termination (2 x 60 Ω plus a centre capacitor), switched by a small latching signal relay. It holds its state with zero current and survives bus fault voltages that would break an analog switch.
- **ESD:** a CAN-specific TVS such as Nexperia PESD2CAN.

### ESD on every external port

| Port | Protection |
| --- | --- |
| DC input | Load-dump TVS and LTC4380, already in the power tree |
| USB-C | Low-capacitance TVS array on D+/D−, CC1/CC2 and VBUS |
| CAN | CAN TVS on CANH/CANL |
| Isolated UARTs | Small TVS on each isolated-side line, referenced to that port's isolated ground |
| SWD | Already covered in the debug section |
| U.FL RF ports | Low-capacitance RF ESD diode on GNSS and 2.4 GHz. The PA and FEM ports rely on the DC-grounding choke in the filter, and a gas-discharge arrester at the SMA bulkhead can come later |

### Supply and temperature sensing

- **Input power:** TI [INA238](https://www.lcsc.com/product-detail/C2868250.html) on the protected bus with a shunt. It measures bus voltage (to 85 V), current and power, in one-shot mode so it adds little listen current. This is the main input for energy-aware forwarding.
- **Rails:** switched resistor dividers into the ADC on 7.2 V and 3.8 V. The supercap uses the U5's internal VBAT channel. The dividers are gated so they draw nothing while idle.
- **Board temperature:** two TI [TMP1075](https://www.lcsc.com/product-detail/C2870250.html) sensors (-55 to +125 °C) on I2C, one beside the PA heat path and one by the radios and TCXOs, plus the U5's internal sensor.

### Buttons and LEDs

- **Buttons:** reset, BOOT0 and user, all C&K KSC sealed tactile switches. BOOT0 has a pull-down, and the button pulls it high. The user button goes to an EXTI-capable GPIO so it can wake the node from Stop mode.
- **LEDs:** Martin's four LEDs, plus an **amber high-power / licensed-mode LED** (decision, Martin, 2026-12-09). Firmware lights it whenever an amateur band or either 5–10 W PA is enabled. To make it fail-safe, drive it from the same signal that enables the PA rail, so it lights even if firmware misbehaves.
- **LED disable:** a configuration setting, not a physical switch, because a switch would complicate weather-sealing. Every LED is GPIO-driven, so firmware can turn them all off. Whether the amber LED may also be turned off is a policy question for the licensed-mode configuration.

**Pin budget update.** These features add about 23 pins: GNSS, CAN relay, sensor alerts, buttons, LEDs and the divider gates. That brings the total to about 98 of the TFBGA169's 136 I/Os.

## Test points and pogo-pin fixture

> With the two-board stack, test points go on each board's inner (bare) face and each board gets its own fixture; see the two-board stack section.

**All test points go on the bottom side, on a regular grid, so a mating pogo-pin board can program, power and test a node without any connector fitted.** The schematics and layout, when they are drawn, include that fixture board as a second KiCad project.

**Pad rules**

- 1.0 mm minimum round pads, with 1.5 mm preferred, and no solder mask or paste.
- At least 2.54 mm between centres, at least 2.5 mm from the board edge, and clear of component bodies and tall parts.
- Silkscreen labels with the net names.

**Power rail test points**

- Inputs: DC input, USB VBUS, protected bus.
- Converters: 7.2 V PA rail, 3.8 V always-on rail, MCU SMPS output.
- 3.3 V LDOs: MCU, LR2021, CC1200.
- Switched rails: FEM, GNSS, the isolator supplies (node side, all four ports).
- Backup: supercap / VBAT.
- Ground: at least four ground points spread across the board.

**Signal test points**

- **Programming:** SWDIO, SWCLK, SWO, NRST, BOOT0, VTref. The fixture can then flash a bare board.
- **Buses:** USB D+/D−, I2C SDA/SCL, CANH/CANL, and the MCU side of each isolated UART.
- **GNSS:** LPUART1 TX/RX and PPS.
- **Radios:** SPI clock, chip selects, BUSY and IRQ for both radios.
- **PA control:** enable, the two VGG DAC outputs, and the forward and reflected detector inputs.
- **Antenna bias:** the GNSS bias enable and its fault line.

RF is tested through the U.FL connectors, not pogo pins.

**Fixture board**

- A mirrored copy of the test-point pattern carrying spring probes in receptacles (Mill-Max or P75/P100-class probes).
- Two tooling pins through non-plated holes on the node, ideally shared with mounting holes once Martin places them.
- Connectors on the fixture: a 10-pin SWD header for the probe, a current-limited bench supply input, and a series shunt so sleep current can be measured. Also USB-C, a CAN connector, and UART headers.
- The fixture stays passive (no MCU of its own), so it never needs firmware.

KiCad can export the test-point positions from the node's bottom layer, which keeps the fixture in step whenever the node layout changes.

## Board area and enclosure

> The single-board outline below is superseded by the [two-board stack](#two-board-stack-proposed-2026-12-09-awaiting-martins-review) proposal. The block-by-block breakdown still holds and feeds it.

**Plan on about 12,000 mm² for a 6-layer board with components on the top side only, for example 110 x 110 mm or 160 x 75 mm. Allow about 14,500 mm² if it ends up as 4 layers.** These are my estimates, about ±30%, built up block by block from typical footprints. The 6-layer figure matches the via-in-pad the BGA already needs. The bottom side stays free for test points and thermal pads against the shell.

| Block | Estimated area (mm²) | What drives it |
| --- | --- | --- |
| 2 m PA chain | 1,600 | PA module, PIN T/R switch, 7-pole low-pass filter with large air-core inductors, coupler, MMCX |
| 70 cm PA chain | 1,200 | Same parts; smaller filter |
| 4 isolated UART ports | 1,000 | Isolators, ESD and connectors, plus the creepage gap across each barrier |
| Input protection and OR-ing | 900 | DC connector, fuse, SM8S-class TVS (large package), LTC4380 and FET, two ideal diodes and FETs, INA238 and shunt |
| PA buck-boost | 900 | LT8390, four FETs, power inductor, bulk capacitors |
| LR2021 section | 600 | Chip, TCXO, sub-GHz and 2.4 GHz matching, shield frame |
| CC1200 section | 450 | Chip, TCXO, matching, shield frame |
| Debug, buttons, LEDs, RTC, sensors | 450 | SWD header, three 6.2 mm switches, LEDs, supercap, crystal, two TMP1075 |
| Always-on buck, LDOs, load switches | 400 | LT8609S, inductor, three TPS7A20, switches |
| MCU | 400 | TFBGA169, decoupling, SMPS inductor, crystals |
| CAN | 400 | Transceiver, latching relay, ESD, connector |
| SKY66420 front end | 350 | FEM, low-pass filter, U.FL |
| GNSS | 350 | Module, bias network, U.FL, shield frame |
| USB-C | 200 | Connector, ESD |
| Flash | 150 | WSON-8 and SOIC-8 |
| **Blocks total** | **about 9,350** |  |
| Inter-block routing, isolation and edge clearance | +25–40% | Gives about 12,000 (6 layers) to 14,500 (4 layers) |

**Layout constraints that shape the outline**

- **PA modules on one long edge.** Their flanges then bolt straight to the extrusion wall. This decides which edge faces the shell. Please confirm the module outline dimensions against Mitsubishi's drawing.
- **External connectors on the opposite edge or an end:** DC input, USB-C, CAN and the four UART ports. The U.FL connectors can sit anywhere, because the pigtails run to the case SMAs.
- **Quiet corner for the TCXOs and radios,** away from the PAs and buck-boost.
- **Isolation gaps** for each UART port run to the board edge, so they need edge length.

### Heat paths to the aluminium shell

| Source | Heat while transmitting | Path to the shell |
| --- | --- | --- |
| RA07M PA module, one active at a time | about 7–10 W | Flange bolted directly to the shell with thermal compound or a pad. This path dominates |
| LT8390 FETs and inductor | about 1 W at full PA load (estimate) | Thermal vias under the FETs to bottom copper, then a gap pad to the shell |
| SKY66420 FEM | about 0.5–0.7 W at +27 dBm | Exposed pad with thermal vias, then a gap pad |
| LTC4380 MOSFET | Near zero normally; large but brief during a load dump | Copper area sized for the FET's safe operating area. A shell contact helps but is not essential |
| LT8609S, LDOs, ideal-diode FETs, PIN diodes | Under 0.3 W each | Board copper only |

The TMP1075 by the PA reports the heat path's real temperature, so firmware can limit transmit duty cycle. The second sensor near the TCXOs warns when gradients may pull the radios off frequency. The shell also acts as an RF shield and ground, so bond it to board ground at the connector edge.

**Power.** NAND standby is about 10 µA, and NOR deep power-down is around 1 µA. Either is small next to the receiver, so no load switch is needed.

## Two-board stack (proposed 2026-12-09, awaiting Martin's review)

**Split the node into a radio board and a power+compute board, stacked with their bare sides facing each other and their component sides facing out onto the two broad walls of the aluminium shell.** Each board comes out at about 6,500 mm² (for example 100 x 65 mm), roughly half the single-board footprint, and the stack is about 24 mm thick inside the shell. Figures are estimates, about ±30%, built from the block table above.

### Partition

| Radio board (faces wall A) | Power+compute board (faces wall B) |
| --- | --- |
| 2 m and 70 cm PA chains: RA07M modules, PIN T/R switches, low-pass filters, couplers, detectors, MMCX | DC input, fuse, load-dump TVS, LTC4380, 2 x LM74700-Q1, INA238 |
| LR2021 with TCXO and matching, SKY66420 FEM, U.FL ports 1 and 2 | LT8390 7.2 V buck-boost, LT8609S 3.8 V always-on buck, MCU LDO, load switches |
| CC1200 with TCXO and matching | USB-C (power + console), UCPD |
| Two TPS7A20 LDOs (LR2021, CC1200) and the FEM load switch, fed from 3.8 V | STM32U5A5, NAND and NOR flash, RTC crystal and supercap |
| TMP1075 by the PAs; detector mux | Four isolated UART ports, CAN with switchable termination |
| Shield frames on both radio sections | GNSS (MAX-M10S) and its U.FL port; SWD, buttons, LEDs; second TMP1075 |

**Why this split rather than power+radio vs compute**

- **Balance.** Power plus radio would be about 8,600 mm² against about 3,800 mm² for compute, so the stack would only shrink by about 28%. Radio vs power+compute comes out at about 5,800 and 6,500 mm², so both boards share one outline.
- **Noise.** The LT8390 switcher and the MCU sit on the other side of two solid ground planes from the TCXOs and receivers. The only switching left on the radio board is the PA chains themselves, which only run while transmitting.
- **GNSS isolation.** The GNSS receiver is a full board away from the 2 m PA, whose 11th harmonic (1,584–1,628 MHz) lands near GPS L1 at 1,575 MHz.
- **One power-entry board.** All external power, the protection and the OR-ing stay on one board. Only regulated, fused rails cross the interconnect.
- **Heat on both walls.** The PA flanges (7–10 W) and the FEM go to wall A. The LT8390 (about 1 W) goes to wall B. The two heat sources no longer share a wall.
- **Layers.** The power+compute board needs 6 layers for the 0.5 mm BGA. The radio board has no BGA and can probably be 4 layers with solid ground under the RF, which cuts cost.

The price of this split is that the 7.2 V PA rail crosses the interconnect at up to about 2.5 A (18 W per 7 W PA). That rail is off while the node listens.

### What crosses the interconnect

No RF and no reference clock crosses. Both TCXOs stay beside their radios.

| Group | Pins | Notes |
| --- | --- | --- |
| 7.2 V PA rail | 4 | 1.5 A per pin, so 6 A capacity for a 2.5 A load. Off in receive |
| 3.8 V always-on | 3 | Feeds the radio LDOs and FEM switch, about 0.45 A peak |
| Ground | 21 | At least one ground between each SPI clock and its neighbours, and 4 returns beside the 7.2 V pins |
| LR2021 | 7 | SCK, MOSI, MISO, NSS, BUSY, IRQ, NRESET. The LR2021's own DIOs drive the FEM and RF switches locally |
| CC1200 | 8 | SCK, MOSI, MISO, CSn, GPIO0/2/3, RESETn. A separate SPI bus from the LR2021 |
| PA control | 8 | PA enable, band select, two T/R controls, two VGG DAC outputs, forward and reflected detector (muxed by band) |
| FEM enable | 1 | Load switch on the radio board |
| I2C | 3 | SDA, SCL, ALERT for the radio-board TMP1075 |
| Board ID | 1 | Resistor divider into an ADC, so firmware can tell radio-board variants apart |
| Spare | 4 | For a later radio-board variant |
| **Total** | **60** | |

- **SPI:** keep SCK at 8 MHz or below, with a series resistor (about 33 Ω) at the MCU end of each clock and data line. Over a 6 mm connector that is plenty of margin.
- **Analog lines:** the VGG and detector signals are slow (power control, not modulation), so ground on both sides is enough. If noise shows up, an I2C ADC on the radio board can replace the two detector lines later.
- **Fail-safe:** PA enable, band select and the T/R lines have pull-downs on the radio board. With the boards separated or the MCU in reset, both PAs stay off. The amber LED is still driven from the PA-rail enable on the power+compute board.

### Board-to-board connector

**Pick: 1.27 mm pitch, 2 x 30 SMD socket and header pair.** For example, the BOOMELE [1.27-2*30P SMD female](https://www.lcsc.com/product-detail/Female-Header_Double-female-header2-30-pitch1-27mm-SMD_C72530.html) (LCSC C72530, 4.3 mm body, 1.5 A per pin, -55 to +105 °C, 631 in stock and about US$0.30 at the time of checking), with the matching 1.27 mm SMD male header on the other board. Mated height is about 6 mm; confirm it from the exact pair chosen in KiCad. The connector is about 38 mm long.

**Runner-up: Hirose DF40 80-pin** ([DF40C-80DP header, C294544](https://jlcpcb.com/partdetail/hrs_hirose-DF40C_80DP_0_4V_51/C294544), with a DF40C or DF40HC receptacle for 1.5 to 4.0 mm mated height). It is about 18 mm long, but it is rated only 0.3 A per contact and -35 °C, is fragile during repeated development mating, and would need about 12 contacts just for the PA rail.

Reasons for the 1.27 mm pair:

- 1.5 A per pin handles the PA rail on 4 pins.
- -55 to +105 °C covers the temperature target.
- It is cheap and stocked at LCSC.
- It is easy to probe and rework.
- A 1.27 mm IDC ribbon can "unfold" the stack for bench debugging. Limit PA power when running unfolded, because ribbon conductors are not rated for 2.5 A.

**Assembly note.** The connector sits on each board's otherwise bare inner face, so both boards need two-sided assembly at JLC (one part on the second side). Hand-soldering the connector is the cheap alternative for the first run. Two or more M2.5 or M3 standoffs of the mated height, sitting next to the connector, carry the mechanical load and hold alignment.

### Stack height

| Layer, from wall A to wall B | Height (mm, estimate) | What sets it |
| --- | --- | --- |
| Radio board outer gap | about 7 | RA07M module body plus thermal pad; confirm on Mitsubishi's outline drawing |
| Radio board | 1.6 | |
| Inner gap | about 6 | Mated connector height |
| Power+compute board | 1.6 | |
| Power+compute outer gap | about 7 | LT8390 power inductor (about 6 mm) plus gap pad |
| **Inside the shell** | **about 23–24** | About 28 mm outside with 2 mm walls |

Parts lower than the tallest one on each face reach the wall through thicker gap pads, or through bosses machined into the wall under the main heat sources (the PA flanges, FEM, LT8390). Shield cans and low parts that dissipate nothing need no contact.

### Enclosure and assembly

- **The PAs no longer need to sit on a board edge.** The whole radio face looks at wall A, so the RA07M flanges can bolt to the wall wherever routing is best. Screwing them in from outside, through the wall into the flange, means the stack can be assembled first, put in the shell, and then bolted, with sealing washers on the screws.
- **A clamshell or a U-channel with a lid works better than a slide-in extrusion.** Sliding a stack into a closed extrusion would drag across the thermal pads before compressing them.
- **External connectors** (DC, USB-C, CAN, four UARTs) all sit on one end of the power+compute board. Keep them under about 6.5 mm tall so they fit the outer gap, or use sealed panel connectors on the end cap with a short harness to board headers, which is better for weather-sealing anyway.
- **SWD header, buttons and LEDs** go at the same end of the power+compute board's outer face, reachable with the end cap off. LEDs use light pipes through the end cap.
- **U.FL and MMCX ports** can be anywhere on the radio board, since pigtails run to the case SMAs. Leave pigtail clearance in the 7 mm outer gap; right-angle MMCX plugs help.

### Test points and pogo fixtures

**Test points move to each board's inner face, which is now the bare side.** That keeps the same rule (all test points on one side) and leaves the outer faces free for components and thermal pads.

- **Each board is tested on its own, before mating,** on its own pogo fixture. That gives two fixture boards (or one fixture with two nests) instead of one.
- **Each fixture carries the mating half of the board-to-board connector.** The fixture can then power the board and stand in for the other board: 3.8 V and a current-limited 7.2 V into the radio board, and dummy loads on the power+compute board's rail outputs.
- **The connector needs a pocket in the fixture's probe plate,** or the fixture plugs into it directly and uses it for alignment alongside the tooling pins.
- **The mated stack is tested through SWD, USB-C and the RF ports.** The power rails can be checked at the connector's pins through an unfolding ribbon if needed.
- **The rail list from the test-point section splits by board.** The radio board has 3.8 V in, 7.2 V in, the two radio LDOs and the FEM switch output. The power+compute board has everything else.

## Handset links (BLE and Wi-Fi) and modular SKUs (proposed 2026-12-12, awaiting Martin's review)

**Wi-Fi is not designed in yet, and neither is BLE.** The LR2021's 2.4 GHz path runs LoRa, FLRC and FSK, not Wi-Fi. It does have a BLE packet mode (1M, 2M and Coded PHYs), but only at the PHY level, with no link layer. It could send BLE advertising beacons, but it can't hold a connection to a phone, and it is busy with the mesh anyway.

**Pick: an Espressif [ESP32-C6-MINI-1U-H4](https://www.lcsc.com/product-detail/C20627095.html) as a Wi-Fi and BLE coprocessor on the power+compute board.**

| Item | ESP32-C6-MINI-1U-H4 |
| --- | --- |
| Radios | Wi-Fi 6 (2.4 GHz), Bluetooth LE 5, IEEE 802.15.4 |
| Temperature | -40 to +105 °C (H4 and H8 variants; N4 is +85 °C) |
| Size | 13.2 x 12.5 x 2.4 mm, with a U.FL-class connector for an external antenna |
| Supply | 3.0–3.6 V, at least 0.5 A peak; about 78 mA in Wi-Fi receive, 73 mA in BLE receive, 35–180 µA in light sleep, 7 µA in deep sleep ([datasheet](https://documentation.espressif.com/esp32-c6-mini-1_mini-1u_datasheet_en.pdf)) |
| Sourcing | LCSC C20627095, an extended part at JLC |
| Certification | Pre-certified module (FCC, CE and others), which shortens the product's own radio approval |

**Why this module**

- **Rust on both sides.** The coprocessor runs our own Rust firmware on esp-hal and [esp-radio](https://docs.rs/crate/esp-radio/latest), with TrouBLE as the BLE host. The node defines its own SPI protocol between the U5A5 and the coprocessor, so there is no AT-command layer or C middleware.
- **One part covers BLE, Wi-Fi and 802.15.4.**
- **The U5A5 stays the only application processor.** The coprocessor is a radio peripheral, so the STM32-only rule for compute still holds.

Caveats:

- esp-radio still needs esp-hal's `unstable` feature, so expect API churn.
- Espressif's Wi-Fi and BLE drivers ship as binary blobs. They are redistributable, but they are not open source.

**Alternatives**

| Option | For | Against |
| --- | --- | --- |
| ST [ST67W611M1](https://wiki.st.com/stm32mcu/wiki/Connectivity:ST67W611M1_overview) (Wi-Fi 6 + BLE 5.4) | ST's own coprocessor, SPI or UART host link | -40 to +85 °C; host side is ST's C middleware, no Rust; closed module firmware |
| ESP32-C5 | Dual-band Wi-Fi (2.4 and 5 GHz). 5 GHz keeps Wi-Fi off the LR2021's 2.4 GHz channels | Newer, less Rust mileage; check temperature grades |
| STM32WBA (BLE only) | Stays in the STM32 family; Cortex-M33 with TrustZone | No Wi-Fi; BLE stack is ST's binary library |

**What phones can use.** BLE GATT works on both Android and iOS, so it is the default handset link: discovery, configuration, and short messages from a phone acting as a leaf node. For bulk transfers the node runs a Wi-Fi access point that phones join on demand. Android also supports Wi-Fi Direct and Wi-Fi Aware, but iOS does not allow ad-hoc Wi-Fi to third-party devices, so the access point is the cross-platform route. Wi-Fi client mode also gives a cheap internet uplink wherever a hotspot or router survives. That is a carrier for the encrypted, non-amateur modes.

**Circuit**

- **Interface to the U5A5:**
  - SPI (SCK, MOSI, MISO, CS) plus a handshake and an IRQ line, for traffic.
  - EN and the boot-strap pin (IO9), plus UART TX/RX to the ESP32's ROM bootloader. This lets the node's OTA process update the coprocessor too.
  - About 10 pins in all, bringing the pin budget to about 108 of the TFBGA169's 136 I/Os.
- **Power:** a 1 A LDO from the 3.8 V rail, enabled by the MCU; a TPS7A20 is too small for the Wi-Fi transmit peaks. Total 3.8 V load stays under the LT8609S's 2 A.
- **Power modes:**
  - BLE stays on, with the coprocessor in light sleep between connectable advertisements. My estimate is under 1 mA average at a 1 s advertising interval, which needs measuring. With LE Coded advertising added (see BLE long range below), the estimate rises to about 1–3 mA.
  - Wi-Fi turns on only on demand: a request over BLE, the user button, or a configured uplink.
- **Antenna:** a sixth RF port (U.FL to a case SMA), kept separate from the LR2021's 2.4 GHz antenna. When the LR2021 transmits at 2.4 GHz, a GPIO "radio busy" line from the U5A5 lets the coprocessor hold off, and the reverse.
- **Area:** about 300 mm² with decoupling and the connector. The power+compute board grows from about 6,500 to about 6,800 mm², for example 100 x 68 mm.

**Export control.** The module has AES and WPA3 crypto. Expect a mass-market 5A992.c classification; confirm it on Espressif's export data.

### BLE long range (LE Coded PHY)

**Decision (Martin, 2026-12-12): the node supports LE Coded PHY.** The routing simulator's leaf-mode sweep shows phone-to-node range dominates delivery. It delivered about 37–51% at 30 m, 67–81% at 50 m and about 95% at 100 m.

**Support in the chosen parts and stack**

| Layer | Coded PHY status |
| --- | --- |
| ESP32-C6 controller | Supported: LE Coded S=2 (500 kbit/s) and S=8 (125 kbit/s), LE 2M and advertising extensions ([Espressif feature status](https://docs.espressif.com/projects/esp-idf/en/v6.0.1/esp32c6/api-guides/ble/ble-feature-support-status.html)) |
| TrouBLE host | Advertising parameters take a primary and secondary PHY, and `PhyKind` includes `LeCoded` and `LeCodedS2` ([docs](https://docs.embassy.dev/trouble-host/git/default/prelude/enum.PhyKind.html)). A connection made from coded extended advertising starts on the coded PHY. An explicit PHY-update call on a connection was not confirmed; bt-hci's raw LE Set PHY command is the fallback |
| esp-radio | Exposes Espressif's controller to TrouBLE over HCI, so the controller's Coded PHY support should carry through. Not yet verified on hardware |
| Android | Hardware-dependent. Many recent phones support it; the app checks `BluetoothAdapter.isLeCodedPhySupported()` |
| iOS | **Not supported.** Core Bluetooth does not expose Coded PHY to apps, and Apple gives no roadmap ([Apple forum](https://developer.apple.com/forums/thread/804458)) |

**Consequences**

- **Advertise on two sets at once:**
  - a legacy 1M set for iPhones and older Androids;
  - an extended coded (S=8) set for long range.
  
  Check early that the ESP32-C6 controller and TrouBLE handle both sets concurrently. This goes on the firmware spike list.
- **iPhone users get 1M range only.** The routing design should not assume coded range for every handset.
- **Power:** an S=8 packet is about 8 times longer on air than at 1M. With both sets at a 1 s interval, my estimate is about 1–3 mA average, up from under 1 mA. That is still below the LR2021's 5.7 mA receive current. The interval and the coded set's schedule are configuration settings, and the figure needs measuring.
- **The link is asymmetric.** A phone transmits at roughly 0–10 dBm and often from a pocket, so the uplink from phone to node usually limits range. Node receive sensitivity and antenna gain help both directions; extra node transmit power helps only the downlink.

**Antenna and placement**

- **External antenna, never inside the shell.** Use a vertical omni on the case SMA, mounted as high and clear as the installation allows. Phones are near ground level and body-shadowed, with roughly 5–10 dB of body loss (estimate).
- **Antenna gain:**
  - 2–5 dBi.
  - A 5 dBi collinear flattens the pattern towards the horizon, where the phones are.
  - EU 2.4 GHz is capped at 100 mW (20 dBm) EIRP, so firmware lowers conducted power by the antenna gain. The antenna gain is a per-installation setting in the regulatory profile.
- **Keep the cable loss down.**
  - A long U.FL pigtail can lose 1–3 dB at 2.4 GHz, and every 6 dB halves free-space range.
  - Keep the pigtail short, or use a thicker coax with an MMCX on the board for this port as well.
  - Place the ESP32 module close to the case connector.
- **Isolation from the LR2021's 2.4 GHz antenna:**
  - Use separate antennas, spaced apart (cross-polarised if possible). Aim for 20–30 dB of isolation (estimate).
  - Keep the "radio busy" arbitration line.
  - Wi-Fi and BLE share the ESP32's single antenna by time-sharing, which is fine.
- **No external BLE front end on the first run.** A 2.4 GHz LNA/PA would gain a few dB but would void the module's pre-certification. Antenna height, gain and cable loss come first. Revisit if field tests fall short.
- **Field test:** add a phone-to-node range test (1M vs Coded S=8, Android, at 30/50/100 m) to the hardware bench runbook, so the simulator's range assumptions get checked.

### Modular SKUs: a common core plus radio modules

The SKUs are diverging:

- A licence-free node.
- A licensed high-power node.
- A bridge.
- Now handset links on every SKU.

**Recommendation: make the two-board stack the module system, rather than adding a new one.**

- **Core board (one design for every SKU):** today's power+compute board, with power entry and protection, MCU, storage, GNSS, isolated UARTs, CAN, USB-C, and now the Wi-Fi and BLE coprocessor. Everything every SKU needs lives here.
- **Radio modules on the 60-pin interconnect.** The board-ID line already lets firmware tell modules apart. Freeze and version the interconnect pinout as a written specification.
  - **R1 licence-free:** LR2021 + SKY66420 FEM only. No PAs, so the 7.2 V pins go unused. Smallest, cheapest, 4 layers.
  - **R2 full:** LR2021 + FEM + CC1200 + both 7 W PA chains (today's radio board).
  - Later modules, such as other bands or other radios, plug into the same interconnect.
- **Bridge as an expansion module, not a separate board design.**
  - Give the core a small second expansion header: SPI, I2C, UART, two GPIOs, 3.8 V and ground.
  - An Ethernet module is then an SPI controller there, such as the ADIN1110 (105 °C) or W5500 (85 °C).
  - This reverses the earlier separate-H573-bridge recommendation, so that every SKU runs one firmware on one MCU.
  - Wi-Fi client mode may cover many bridge sites with no extra hardware.
- **Where not to modularize:**
  - Power entry, the MCU and the handset radios stay on the core.
  - No socketed RF modules below board level. Each radio module needs its own radio approval anyway, and a whole-board module keeps shielding and filtering under our control.
- **Enclosure:** one shell for all SKUs. An R1 node has no PA flanges, so wall A only needs a gap pad under the FEM.

## Radio

**Pick: Semtech [LR2021IMLTRT](https://www.mouser.com/pdfDocs/63293790LR20xxDatasheet_V2_2.pdf).** It is the most flexible single transceiver on the market today. It tunes continuously from 150 to 960 MHz and also from 1.5 to 2.5 GHz, on a second RF path. It supports LoRa (on-air compatible with SX126x), (G)FSK, (G)MSK, 4-FSK, FLRC up to 2.6 Mbps, O-QPSK and OOK, and can transmit LR-FHSS and DBPSK. Output reaches +22 dBm sub-GHz and +12 dBm at 2.4 GHz. It draws 5.7 mA in receive and 470 nA asleep, and has RX duty cycling and multi-SF channel activity detection for low-current listening. Each band has its own receiver input, so no RF switch is needed between them.

**Runner-up: Semtech SX1262IMLTRT.** It covers the same 150 to 960 MHz with LoRa and (G)FSK, +22 dBm, and slightly lower receive current. Its Rust support is the most mature: [lora-phy](https://docs.rs/crate/lora-phy/latest) on Embassy. It lacks FLRC, 4-FSK, O-QPSK and 2.4 GHz. It is the low-risk fallback if the LR2021 driver or supply lets us down, and it can talk to LR2021 nodes over LoRa.

| Chip | Frequency coverage | Modulations | Max TX | RX current | Max ambient | Rust driver | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [LR2021](https://www.mouser.com/pdfDocs/63293790LR20xxDatasheet_V2_2.pdf) | 150–960 MHz, 1.5–2.5 GHz | LoRa, (G)FSK, (G)MSK, 4-FSK, FLRC, O-QPSK, OOK; LR-FHSS and DBPSK TX only | +22 dBm; +12 dBm at 2.4 GHz | 5.7 mA | +85 °C | [lr2021](https://docs.rs/crate/lr2021/0.14.0): async, Embassy, MIT, early 0.x | **Pick** |
| SX1262 | 150–960 MHz | LoRa, (G)FSK | +22 dBm | about 4.6 mA (from memory) | +85 °C | [lora-phy](https://docs.rs/crate/lora-phy/latest): mature | **Runner-up** |
| [CC1200](https://www.ti.com/product/cc1200) | 137–158, 164–190, 205–237, 274–317, 410–475, 820–950 MHz | 2/4-(G)FSK, (G)MSK, ASK, OOK; up to 1.25 Mbps | +16 dBm | 19 mA; 0.5 mA in sniff mode | +85 °C | None mature | Included as second radio (2 m, 70 cm) |
| SX1276 | 137–1020 MHz | LoRa, FSK, OOK | +20 dBm | about 10.8 mA (from memory) | +85 °C | lora-phy | Legacy; no reason to choose it over SX1262 |
| [S2-LP](https://www.st.com/en/wireless-connectivity/s2-lp.html) | 413–479, 826–958 MHz | 2/4-(G)FSK, OOK, ASK; up to 500 kbps | +16 dBm | 7 mA | +105 °C | None mature | Only one meeting 105 °C, but no LoRa and narrow coverage |
| [AX5043](https://octopart.com/part/onsemi/AX5043-1-TW30) | 27–1050 MHz (low end needs an external VCO inductor) | FSK, MSK, 4-FSK, GFSK, ASK, PSK | about +16 dBm | not checked | +85 °C | None | Widest tuning, weakest ecosystem |

**The 2 m gap.** No LoRa-class chip tunes below 150 MHz, so the LR2021 cannot reach the 2 m amateur band (144–146 MHz in Spain). It does cover 70 cm (430–440 MHz in Spain), US 33 cm (902–928 MHz) and much of 13 cm. 2 m is the busiest emergency amateur band, and EU APRS sits at 144.800 MHz. The reference design therefore carries a second radio, a TI CC1200RHBR, for 2 m and 70 cm. It also lets a licensed node listen on two radios at once. Its 19 mA receive current means it should run in sniff mode or stay powered off on licence-free nodes.

## Power amplifiers and RF front end

**Yes, external amplification is needed for anything above about 150 mW.** The LR2021 tops out at +22 dBm (158 mW) and the CC1200 at +16 dBm (40 mW). Only two licence-free bands allow more than that: EU 869.40–869.65 MHz at 500 mW and US 902–928 MHz at 1 W. Power in the 5 to 10 W range is legal only on amateur bands, for licensed operators.

### Legal power by band

| Band | Rule | Max power | Native chip enough? | Front end |
| --- | --- | --- | --- | --- |
| EU 863–868.6, 868.7–869.2, 869.7–870 MHz | SRD, 0.1–1% duty cycle | 25 mW ERP | Yes, turned down | None |
| EU 869.40–869.65 MHz | SRD, 10% duty cycle | 500 mW ERP | No | 860–930 MHz FEM |
| EU 433.05–434.79 MHz | SRD | 10 mW ERP (from memory) | Yes, turned down | None |
| EU 2.400–2.4835 GHz | Wideband data | 100 mW EIRP (from memory) | Partly: LR2021 gives +12 dBm | Optional +20 dBm FEM |
| US 902–928 MHz | FCC 15.247 | 1 W conducted, 4 W EIRP (6 dBi antenna) | No | 860–930 MHz FEM |
| US 2.4 GHz | FCC 15.247 | 1 W conducted | No | Optional; not in reference |
| 2 m amateur (Spain 144–146, US 144–148 MHz) | Licence | Well above 10 W | No | 2 m PA, CC1200 only |
| 70 cm amateur (Spain 430–440, US 420–450 MHz) | Licence | Well above 10 W; US spread spectrum (LoRa) 10 W | No | 70 cm PA |
| 33 cm amateur (US only, 902–928 MHz) | Licence | US spread spectrum 10 W | No | Same 860–930 MHz FEM up to 0.5 W |

Two US rules shape the protocol. In 902–928 MHz, 1 W needs either hopping over at least 50 channels or a 6 dB bandwidth of at least 500 kHz, such as LoRa at 500 kHz. Hopping over 25–49 channels drops the limit to 250 mW. On amateur bands, US rules allow spread spectrum, which includes LoRa, only on 222 MHz and up, at no more than 10 W. I took the 10 W figure and the 222 MHz floor from memory of 47 CFR 97.311, so check the current text. Spain's power limits for your licence class should also be confirmed, but 10 W is far below the usual VHF/UHF limits.

### Topology

- **Licence-free chain.** LR2021 sub-GHz output feeds a Skyworks **SKY66420-11** front-end module: 860–930 MHz, +27 dBm, 1.5 dB noise-figure LNA, bypass mode, -40 to +85 °C. That covers EU 869.4 MHz at 500 mW and US 915 MHz at 500 mW. Reaching 1 W in the US would need a +30 dBm FEM, which I have not picked.
- **2 m chain.** CC1200 feeds a 2 m PA module. Reference: Mitsubishi **RA07M1317M** (135–175 MHz, 7 W, 7.2 V), which runs from a 2S lithium pack. Alternative: **RA08N1317M** (8 W at 9.6 V, at least 50% efficient, 20 mW drive, which the CC1200 supplies directly).
- **70 cm chain.** CC1200 feeds a 70 cm PA module. Reference: Mitsubishi **RA07M3847M** (378–470 MHz, 7 W, 7.2 V). LoRa on 70 cm at high power would also need an RF switch on the LR2021's sub-GHz output with a second matching network. That is doable, but I'd leave it out of the first board.
- **2.4 GHz.** LR2021 at +12 dBm with no PA in the reference. A +20 dBm 2.4 GHz FEM can come later for EU 100 mW.

LoRa, FSK, 4-FSK and FLRC are constant-envelope, so saturated PA modules like these work with them. OOK and O-QPSK on a high-power chain would need checking for spectral spreading.

### T/R switching

The SKY66420 switches TX and RX internally, so the licence-free chain needs nothing extra. The 2 m and 70 cm chains at 7 W need a switch that handles at least +40 dBm. I recommend a classic PIN-diode quarter-wave T/R switch for each band, for example with Skyworks SMP1302-series diodes (part not checked in detail). It is cheap, robust and well documented. A high-power SOI switch is the alternative if board space matters more.

### Harmonic filtering

Every transmit chain needs a low-pass filter between the T/R switch and the antenna. That way it also cleans the receive path and the switch's own harmonics. Rough targets:

- **860–930 MHz FEM.** Its datasheet allows a second harmonic of up to +7 dBm at +27 dBm output. EU limits above 1 GHz are about -30 dBm, so the filter needs at least 40 dB of rejection near 1.7–1.9 GHz. A 5-pole LC filter or a ceramic low-pass part will do.
- **2 m and 70 cm, 7 W.** Saturated modules typically put out second harmonics only 20–30 dB down. Amateur and EU spurious limits need roughly 60 dB down at these powers. Plan a 7-pole Chebyshev or elliptic LC filter for each band, using C0G capacitors and air-core or high-Q inductors.

Harmonic filters are the one part where the lack of RF test gear really hurts. Use published amateur filter designs or ready-made filter modules, and borrow a spectrum analyser once for type checks before anything goes on air.

### Power control and protection

The RA modules set output power through their gate-bias pin (VGG), so an MCU DAC can set it. Add a directional coupler and RF power detector after each PA. That closes the loop, so the firmware can prove it is within the legal limit for each band and licence profile, and it can detect high reflected power. A broken antenna in the field must make the node cut power, not burn out its PA.

### Current draw and heat

| Chain | Output | Supply | Current | Heat in PA |
| --- | --- | --- | --- | --- |
| LR2021 alone | +22 dBm (158 mW) | 3.3 V | about 105–120 mA | Negligible |
| LR2021 + SKY66420-11 | +27 dBm (500 mW) | 3.3 V | about 280 mA (FEM) plus LR2021 drive | about 0.5 W |
| CC1200 + RA07M1317M or RA07M3847M | 7 W | 7.2 V | about 2.0–2.4 A at 40–50% efficiency | about 7–10 W |
| CC1200 + RA07M at 5 W | 5 W | 7.2 V | about 1.4–1.7 A | about 5–7 W |

The high-power figures are my estimates from the module ratings, not datasheet values. Three design consequences follow:

- The PA rail (7.2 V) needs its own load switch, and VGG must be 0 V in receive. Otherwise the module's idle current wrecks low-current listening.
- A 7 W transmitter turns 7–10 W into heat. Mitsubishi advises a case temperature below 60 °C normally and 90 °C at most. In a sealed box in the sun, that means a heatsink to the enclosure wall, a temperature sensor, and firmware that limits duty cycle.
- With a 2S 3 Ah pack, 7 W at 10% transmit duty cycle costs about 0.2 A on average, giving about 15 hours from the PA alone. High power should be an operator choice for specific links, not a default.

### Temperature exception

The Mitsubishi RA modules are rated for a case temperature of -30 to +90 °C, not -40 °C. I found no 5–10 W VHF/UHF module rated to -40 °C. The fallback is a discrete two-stage design, for example a Mitsubishi RD01MUS2 driver with an **RD06LUS2** final (6.5 W at 3.6 V, 65% efficient, junction to +150 °C, storage from -40 °C). That can be qualified to -40 °C, but it needs RF test gear to tune. I'd use the modules in the reference and treat -30 °C as a documented exception for the licensed high-power option.

## Power tree

**A 12 V car or battery is the main source. USB-C carries the debug console and is a 5 V low-power input only.** Both feed one protected bus. A buck-boost makes the 7.2 V PA rail, so the node runs at full power from 6 to 30 V. That range covers a 2S LiPo and car cranking dips, which a plain buck cannot. While the node listens, the PA rail is off and only the always-on 3.8 V branch runs.

> Diagram (power tree, 9–30 V input to PA, radio and MCU rails) not carried over from the design page; to be redrawn here.

### Power modes

| Source | Voltage it presents | What the node can do |
| --- | --- | --- |
| 12 V car | 9–16 V running; dips to 8, 6, 4.5 or 3 V for 15–20 ms when cranking; load dump 35 V suppressed, 79–101 V unsuppressed | Full power. Transmit pauses if the bus sags below 6 V |
| 12 V battery (lead-acid, LiFePO4) | about 10.5–14.6 V | Full power |
| 24 V system | up to 30 V | Full power |
| 2S LiPo | 6.0–8.4 V | Full power through the buck-boost; firmware cut-off near 6.4 V (3.2 V per cell) |
| USB-C at plain 5 V | 5 V | Listen, compute, licence-free FEM at +27 dBm; the 5–10 W PAs stay off |

Car figures are from [ADI's summary of ISO 16750-2](https://www.analog.com/en/resources/analog-dialogue/articles/protecting-and-powering-automotive-electronics-systems-with-no-switching-noise.html). Each 7 W PA needs about 18 W in, which a 5 V brick cannot supply reliably, hence the reduced mode. USB-C PD full power is deferred: not in the first run, but possible later as a firmware feature with no hardware change (see USB-C input below).

### Recommendation on 2S LiPo

**Support it: replace the PA buck with a buck-boost.** The buck-boost is needed anyway. A 12 V car dips to 6 V or less while cranking, and a buck cannot hold 7.2 V below about 7.6 V in. Once the PA rail is buck-boost, 2S LiPo, 3S LiPo, 12 V and 24 V all work with no extra parts. The cost, by my estimate, is about US$4–6 more in BOM (controller, four MOSFETs instead of an integrated buck), a little more board area, and 2–4 points of efficiency. Its switching noise is a radio concern, but it only runs while transmitting and has spread spectrum, so I consider that manageable. LiPo charging and balancing stay out of the node.

### USB-C input

**Decision (Martin, 2026-12-11): USB-C carries the CDC-ACM console (embassy-usb) and a 5 V low-power input only.** Full power over USB-C is dropped from the first run. One 7 W PA needs about 18 W in, which takes PD at 15 V or a 9 V source that really delivers 2 A or more. Phones and plain 5 V bricks cannot do that, so full power over USB-C would rarely be practical in the field.

The hardware is unchanged. CC1 and CC2 still go to the U5A5's UCPD pins, and its dead-battery Rd presents a 5 V sink, so PD negotiation can be added later as a firmware feature at no hardware cost. Firmware gates the high-power PAs on the DC input being present, not on a PD contract.

The U5A5 dead-battery behaviour should still be checked early, because it is what lets an unpowered node boot from USB-C.

Caveat for power banks: many switch off when the load stays below roughly 50–100 mA. A listening node draws well under 0.1 W, so a field node on a power bank needs a bank with an always-on or low-current mode, or a periodic keep-alive load. These figures are my estimate from typical power-bank behaviour, not measurements.

### Parts

| Stage | Part | Key figures | Temperature |
| --- | --- | --- | --- |
| Input fuse | Automotive blade fuse or PTC, about 5 A | About 3 A input at 6 V during transmit | Standard |
| Load-dump clamp | SM8S33A-class automotive TVS | Built for load dump; keeps an unsuppressed 79–101 V pulse below the LTC4380's 72 V (part class from memory) | -55 °C and up |
| Reverse, overvoltage | ADI [LTC4380](https://www.analog.com/en/products/ltc4380.html), H grade | 4–72 V, 8 µA, reverse to -60 V; gate clamp set near 36 V to protect the 42 V parts | -40 to +125 °C |
| Source OR-ing | 2 × TI [LM74700-Q1](https://www.ti.com/product/LM74700-Q1) | 3.2–65 V, 80 µA on, 1 µA off; stops USB back-feeding the battery and vice versa | -40 to +125 °C |
| USB-C front end | ESD array on CC and data lines, UCPD in the MCU | 5 V input (PD-capable hardware, PD not in first-run firmware) | Pick a -40 to +125 °C ESD part |
| PA rail, 7.2 V | ADI [LT8390](https://www.analog.com/en/products/lt8390.html) 4-switch buck-boost controller | 4–60 V in, 150–650 kHz, spread spectrum; EN low in receive. Runner-up: TI LM5176-Q1 | H or J grade; confirm range |
| Always-on rail, 3.8 V | ADI [LT8609S](https://www.analog.com/en/products/lt8609s.html) | 3–42 V in, 2 A, under 2.5 µA Iq, spread spectrum | I grade; confirm range |
| Radio and MCU rails, 3.3 V | 3 × TI [TPS7A20](https://www.ti.com/product/TPS7A20) | 300 mA, 7 µVrms, 6.5 µA Iq; separate supplies keep digital noise off the VCOs | -40 to +125 °C |
| FEM and isolator rails | Load switches from 3.8 V | SKY66420 runs at 2.0–4.8 V, about 280 mA at +27 dBm | Pick -40 to +125 °C parts |

**Listening overhead.** The protection and regulators draw about 110 µA at rest: 80 µA for the active LM74700-Q1, 8 µA for the LTC4380, about 2.5 µA for the LT8609S and about 20 µA for the LDOs. The idle source's ideal diode can be disabled down to 1 µA. That is about 2% of the LR2021's 5.7 mA receive current. Burst-mode buck efficiency matters more, giving roughly 2 mA from a 12 V input (estimate).

**Cranking.** The 3.8 V branch keeps running down to about 4 V of input, so the MCU and receiver ride through most dips. The 15–20 ms severe dip to 3 V needs a hold-up capacitor on the always-on branch, or a clean brown-out reset.

## JLCPCB assembly and sourcing

**The first development run uses standard-temperature parts wherever they are pin- and function-compatible with the extended-temperature parts. Each row names the extended part, which exists for the production design.** Even with that relaxation, four items still cannot come from JLC/LCSC stock: the STM32U5A5AJH6Q, the LR2021, the RA07M PA modules and the LTC4380. Those go through JLC Global Sourcing or consignment, or are fitted by hand. Global Sourcing buys from authorised distributors and holds the parts for your PCBA order. JLC quotes 9–20 business days to purchase, plus 1–3 days of review ([JLC help](https://jlcpcb.com/help/article/How-to-use-JLCPCB-Global-Sourcing-Parts-Service)). Stock figures are LCSC page snapshots from October to December 2026, so check them live in the KiCad JLC plugin. Every IC is an Extended part at JLC, which carries a per-part loading fee; only commodity passives are Basic.

| Function | First-run part | Extended-temperature equivalent | First-run source (LCSC stock snapshot) |
| --- | --- | --- | --- |
| MCU | [STM32U5A5AJH6](https://jlcpcb.com/partdetail/STMicroelectronics-STM32U5A5AJH6/C29603525)Q, TFBGA169, -40 to +85 °C, internal SMPS | STM32U5A5AJH3Q (same SMPS pinout, 125 °C) | **Global Sourcing** (LCSC stocks only the non-SMPS AJH6) |
| Sub-GHz and 2.4 GHz radio | LR2021IMLTRT | Same part (-40 to +85 °C is the only grade) | **Global Sourcing** (LCSC has only modules) |
| Fallback radio footprint | [SX1262IMLTRT](https://www.lcsc.com/product-detail/C191341.html) | Same part | JLC stock (14,987) |
| 2 m and 70 cm radio | [CC1200RHBR](https://www.lcsc.com/product-detail/C122881.html) | Same part | JLC stock (186) |
| 860–930 MHz FEM | [SKY66420-11](https://www.lcsc.com/product-detail/C2654477.html) | Same part | JLC stock (64; buy early) |
| 2 m and 70 cm PAs | RA07M1317M, RA07M3847M | None at -40 °C; discrete RD06LUS2 design | **Buy separately, hand-solder** to heatsink |
| UART isolator | [ISO7721DR](https://www.lcsc.com/product-detail/Digital-Isolators_Texas-Instruments_ISO7721DR_Texas-Instruments-Texas-Instruments-ISO7721DR_C366164.html) | Same part (already -55 to +125 °C) | JLC stock (16,993) |
| Self-powered UART option | [ISOW7721DFMR](https://www.lcsc.com/product-detail/Digital-Isolators-with-Iso-power_Texas-Instruments-ISOW7721DFMR_C7290753.html) | Same part (already -40 to +125 °C) | JLC stock, quantity not checked |
| Surge stopper | LTC4380IMS-2 ([JLC](https://jlcpcb.com/partdetail/AnalogDevices-LTC4380IMS_2TRPBF/C688471), -40 to +85 °C) | LTC4380H grade (125 °C) | **Global Sourcing** likely; JLC shows no stock. Check that the version's clamp option suits the design. Fallback: TI LM7481-Q1 |
| Ideal diodes | [LM74700QDBVRQ1](https://www.lcsc.com/product-detail/C2941042.html) | Same part (already 125 °C) | JLC stock (2,043) |
| PA buck-boost | [LT8390EFE](https://www.lcsc.com/product-detail/DC-DC-Controllers_Analog-Devices-LT8390EFE-TRPBF_C673802.html) | LT8390H or J grade | JLC stock (993) |
| Always-on buck | LT8609SEV ([JLC](https://jlcpcb.com/partdetail/AnalogDevices-LT8609SEVPBF/C674006)) or [LT8609SIV](https://www.lcsc.com/product-detail/C580305.html) | LT8609SIV (-40 to +125 °C junction) | JLC stock (SIV: 84) |
| 3.3 V LDOs | [TPS7A2033PDBVR](https://www.lcsc.com/product-detail/C2862740.html) | Same part (already 125 °C) | JLC stock (142,470) |
| SWD connector | [FTSH-105-01-F-DV-K-P-TR](https://www.lcsc.com/product-detail/C5250218.html) | Same part (-55 to +125 °C) | JLC stock (785) |
| Reset switch | C&K KSC, silver contact ([example](https://www.lcsc.com/product-detail/C221740.html)), -40 to +85 °C | Same KSC footprint with gold contacts (-40 to +125 °C) | JLC stock (164 of that example) |
| Bridge MCU and PHY | STM32H573IIK6, DP83822IF | STM32H573IIK3Q, DP83822HF | Not checked yet |

**BGA limits.** JLC's Economic PCBA handles BGA down to 0.5 mm pitch, and Standard PCBA to 0.3 mm. X-ray inspection is included whenever there is a BGA ([JLC capabilities](https://jlcpcb.com/capabilities/pcb-assembly-capabilities)). Both 125 °C U5A5 packages are 0.5 mm pitch, so assembly is within limits. Fan-out is the real constraint: 0.5 mm pitch leaves no room for a via between pads. Plan a 6-layer board with filled and capped via-in-pad under the MCU, and confirm JLC's current via-in-pad terms in their quote tool. The first-run AJH6 has the same 0.5 mm pitch, so the same rule applies.

**SMPS caveat.** The stocked AJH6 has no internal SMPS. The SMPS versions (AJH6Q, AJH3Q) use a few balls for the converter, so they are not a drop-in swap; ST's U5 hardware guide lists which balls. The SMPS cuts run current a lot, which matters for the production node. Decision (Martin, 2026-12-09): the reference layout targets the SMPS pinout. The first run uses AJH6Q through Global Sourcing; production uses AJH3Q.

**KiCad.** The JLC plugin maps LCSC part numbers to footprints. For the Global Sourcing parts, add the manufacturer part number as a field so the BOM export carries it, and check JLC's rotation offsets for the BGA and the QFN radios on the first order.

## Temperature grade

"Extended temperature" needs one firm definition, because the radio market tops out at +85 °C. The STM32 picks come in a -40 to +125 °C grade (suffix 3). Every flexible sub-GHz transceiver above is rated -40 to +85 °C: LR2021, SX1262, SX1276, CC1200 and AX5043. The only exception is the S2-LP, at +105 °C, and it is far less flexible.

My suggestion: define the reference node as -40 to +85 °C ambient for every part, which is the industrial grade. Use 125 °C MCU grades anyway, for margin inside a sealed, sun-loaded enclosure. If +105 °C or more is a hard requirement, the radio choice collapses to the S2-LP, and the LoRa range and frequency agility are lost.

The SKY66420-11 front-end module is rated -40 to +85 °C and fits that rule. The Mitsubishi 5–10 W PA modules are rated -30 to +90 °C case and do not; see the Power amplifiers section.

## Open questions and legal flags

**Decisions needed from Martin**

1. Temperature definition: -40 to +85 °C for everything, or a stricter limit that rules out LoRa-class radios?
2. Is -30 °C acceptable for the licensed 5–10 W PA modules, or should the high-power option use a discrete design qualified to -40 °C?
3. Is one CAN FD bus enough? The U5A5 has one; the U3C5 and H573 have two.
4. Is BGA assembly acceptable at the chosen fab? The 125 °C U5A5 grades come in no other package.
5. Bridge: a separate H573 board, as recommended, or one U5A5 firmware with an SPI Ethernet controller? Update 2026-12-12: the modular-SKU proposal recommends the U5A5 + SPI Ethernet expansion module, so one firmware runs every SKU.
6. LR2021 driver: build on the community [lr2021](https://docs.rs/crate/lr2021/0.14.0) crate, where LoRa support is still marked partial, or write our own over its register layer?
7. (Resolved 2026-12-11) USB-C PD full power dropped from the first run; USB-C is console plus 5 V low-power input.
8. Two-board stack: radio board vs power+compute, as proposed, with a 1.27 mm 60-pin interconnect?
9. The TCAN1044AV needs a 5 V VCC (4.5–5.5 V, to verify), and the power tree has no 5 V rail yet. Options: a small buck or LDO from the protected bus, or a 3.3 V-supply CAN transceiver such as the TCAN3413 (check its fit and temperature range).
10. Handset links: ESP32-C6-MINI-1U-H4 Wi-Fi/BLE coprocessor, as proposed, or ST67W611M1 / ESP32-C5? LE Coded PHY is now required (Martin, 2026-12-12); the ESP32-C6 supports it, while iOS does not.
11. Modular SKUs: core board plus R1 (licence-free) and R2 (full) radio modules, plus an expansion header for Ethernet?

**Export-control flags (ITAR/EAR, EU 2021/821)**

- Check the ECCNs of the actual parts. STM32U5A5 has hardware crypto, so expect a 5A992 mass-market classification; confirm on ST's export data. The radios have no crypto and are probably EAR99 or 5A991. All of these are my expectations, not verified classifications.
- Frequency agility is the item to watch. EAR 5A001.b.3 and the matching EU entry control radios using spread spectrum or frequency hopping beyond certain parameters, such as user-programmable spreading codes or hop patterns built for anti-jamming. Standard LoRa, LR-FHSS and fixed-channel FSK are fine. Any custom fast-hopping or anti-jam mode should get an export review before it goes into the open repo.
- Nothing here is ITAR-controlled as long as the design stays civilian and humanitarian.

**Radio-law flags (EU and US)**

- The LR2021's 1.5–2.5 GHz path can transmit in bands that need a licence, such as L-band and S-band outside 2.400–2.4835 GHz. The firmware band table must lock transmit to legal ranges for each licence profile.
- EU 868 MHz SRD sub-bands carry duty-cycle or listen-before-talk rules (ETSI EN 300 220). The mesh scheduler has to enforce them, and a CE/RED conformity assessment is needed before any node is fielded.

## Sources

ST product pages and datasheets read on 2026-12-09. Figures marked "from memory" are not from these pages and should be checked.

- [STM32U5A5AJ product page (125 °C TFBGA169 parts)](https://www.st.com/en/microcontrollers-microprocessors/stm32u5a5aj.html)
- [STM32U5A5ZJ product page](https://www.st.com/en/microcontrollers-microprocessors/stm32u5a5zj.html)
- [STM32U5A5 datasheet DS13543](https://www.st.com/resource/en/datasheet/stm32u5a5zj.pdf)
- [STM32U5A5QJI3Q at DigiKey](https://www.digikey.co.uk/en/products/detail/stmicroelectronics/STM32U5A5QJI3Q/21700667)
- [STM32U5G7VJ product page](https://www.st.com/en/microcontrollers-microprocessors/stm32u5g7vj.html)
- [STM32U5G9ZJ product page](https://www.st.com/en/microcontrollers-microprocessors/stm32u5g9zj.html)
- [STM32U3C5VI product page](https://www.st.com/en/microcontrollers-microprocessors/stm32u3c5vi.html)
- [STM32H573II product page](https://www.st.com/en/microcontrollers-microprocessors/stm32h573ii.html)
- [STM32 Summit 2026 launches (Electronic Design)](https://www.electronicdesign.com/technologies/embedded/article/55417773/electronic-design-stm32-summit-2026-introduces-stm32a-stm32g5-stm32h7p-and-ai-tools)
- [LR2021/LR2022/LR2012 datasheet v2.2](https://www.mouser.com/pdfDocs/63293790LR20xxDatasheet_V2_2.pdf)
- [lr2021 Rust crate](https://docs.rs/crate/lr2021/0.14.0)
- [lora-phy Rust crate](https://docs.rs/crate/lora-phy/latest)
- [TI CC1200 product page](https://www.ti.com/product/cc1200)
- [ST S2-LP product page](https://www.st.com/en/wireless-connectivity/s2-lp.html)
- [onsemi AX5043-1-TW30](https://octopart.com/part/onsemi/AX5043-1-TW30)
- [Skyworks SKY66420-11 datasheet](https://www.mouser.com/datasheet/2/472/SKY66420_11_204006I-3365044.pdf)
- [Mitsubishi silicon RF catalogue, June 2026](https://www.mitsubishielectric.com/semiconductors/hf/design_support/catalog/sirf_e_202606.pdf)
- [Mitsubishi RA08N1317M datasheet](https://www.mitsubishielectric.com/semiconductors/hf/products/datasheet/ra08n1317m.pdf)
- [Mitsubishi RD06LUS2 datasheet](https://www.mitsubishielectric.com/semiconductors/hf/products/datasheet/rd06lus2.pdf)
- [NXP AFT05MS004N (end of life)](https://nxp.com/products/rf/rf-power/rf-mobile-radio/136-941-mhz-4-w-7-5-v-wideband-rf-power-ldmos-transistor:AFT05MS004N)
- [47 CFR 15.247](https://www.law.cornell.edu/cfr/text/47/15.247)
- [EU 863–870 MHz sub-band limits (The Things Network summary)](https://thethingsnetwork.org/docs/lorawan/regional-parameters/eu868)
