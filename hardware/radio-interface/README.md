# One-cable USB radio interface

A USB box that connects a computer running AegisMANET to an off-the-shelf radio. One RJ50 (10P10C) jack carries audio,
transmit control and serial data together, so each radio needs one cable for both operating and programming.
The radio side is electrically isolated from the computer.

**Status: paused in December 2026, not built.** This is a draft schematic, revision A0, kept as an open design. Existing
adapters cover most radios; work may resume if AegisMANET users meet a problem that those can't solve. Nothing has been built, simulated or measured. There is no board layout and
no firmware yet.

| File | Contents |
| --- | --- |
| [kicad/](kicad) | KiCad 9 project: overview and four sheets |
| [radio_interface.pdf](radio_interface.pdf) | All pages |
| [bom.csv](bom.csv) | Parts list |

## Radio jack

| Contact | Name | Direction | Use |
| --- | --- | --- | --- |
| 1 | ID | cable | Resistor to GND in the plug; tells the box which cable is fitted |
| 2 | AUX | both | Squelch input, or mode-select output |
| 3 | RXD | from radio | Serial data |
| 4 | TXD | to radio | Serial data, 3.3 V push-pull, open-drain or off |
| 5 | VAUX | to cable | 5 V for active cables, about 75 mA, off by default |
| 6 | PTT | to radio | Pulls to GND to transmit |
| 7 | GND | common | Radio ground, isolated from the computer |
| 8 | MIC | to radio | Transmit audio, no DC |
| 9 | SPK- | from radio | Receive audio return; never joined to GND in the box |
| 10 | SPK+ | from radio | Receive audio |
| Shell | Shield | common | Cable screen |

The jack takes a network plug, so the case needs a prominent "radio only" label. A network plug leaves contacts 1 and
10 open; with no cable identified, the firmware must keep every output off. The circuit holds PTT, TXD and VAUX off
until the firmware drives them.

## Cable identity

The resistor between contacts 1 and 7 in the plug tells the box what kind of cable is fitted. The value stands for an
electrical type, not a radio model. Values are proposed; nothing has been tested.

The reading is `ID_ADC` as a fraction of the 3.3 V supply: (R + 1k) / (R + 11k), from R412 (10k) and R413 (1k). Use 1 %
resistors.

| Cable type | Resistor | Reading | Accept | PTT | TXD | AUX | VAUX | Transmit range |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Shorted | 0 | 0.09 | below 0.18 | off | off | input | off | muted |
| RS-232 cable with a level converter | 2.0k | 0.23 | 0.18 to 0.28 | on | push-pull | input | **on** | microphone or line |
| Data jack with 3.3 V or 5 V serial | 4.99k | 0.37 | 0.325 to 0.425 | on | push-pull | input | off | microphone or line |
| Data or accessory jack, with or without Icom CI-V | 10k | 0.52 | 0.475 to 0.575 | on | open-drain | input | off | microphone or line |
| Radtel 13-contact (reserved until its serial contacts are measured) | 20k | 0.68 | 0.625 to 0.725 | on | open-drain, only while PTT is off | mode select | off | microphone |
| K-plug, and handhelds with one combined jack | 49.9k | 0.84 | 0.785 to 0.885 | on | open-drain, only while PTT is off | input | off | microphone |
| No cable, or a network cable | open | 1.00 | above 0.95 | off | off | input | off | muted |

"On" for PTT means that it follows the computer. Any reading between the windows counts as no cable.

Firmware rules:

- Turn a type's outputs on only after several matching readings in a row, and turn everything off as soon as the reading
  leaves its window.
- Start in the microphone range. Use the line range only when the user has chosen it.
- Never pass a serial break or a long low level to TXD, and count TXD low time towards the transmit time limit.

### If the identity is read wrongly

The contact layout is the first protection. VAUX is the only supply output, it has contact 5 to itself, and only the
RS-232 cable connects that contact. **In every other cable, leave contact 5 open.** A wrong reading then cannot put 5 V
on the radio. TXD drives at most 3.3 V through 330 ohms, PTT and AUX only pull to ground, and MIC carries no DC.

| Mix-up | Worst result |
| --- | --- |
| K-plug cable read as a data jack type | **The radio can transmit by accident.** TXD shares the PTT contact, so each serial byte pulls PTT low. If PTT and TXD drive the contact together, 330 ohms limits the current to 10 mA. |
| Data jack cable read as Radtel | AUX pulls the radio's squelch output to ground through 100 ohms: up to 50 mA from a 5 V output. Serial data stops while transmitting. |
| CI-V cable read as push-pull serial | The box and the radio can drive the shared data line together, at no more than about 10 mA. Radio control fails. |
| Any other cable read as RS-232 | VAUX turns on, but reaches nothing. TXD behaves as in the push-pull rows above. |
| RS-232 cable read as another type | The converter has no power, so radio control fails. |

The order of the values limits these errors. A dirty or loose contact adds resistance, which moves the reading towards
the more restricted types and then towards "no cable". For the K-plug cable to be read as a data jack type, something
must leak from contact 1 to ground, at roughly 17 kilohms or less.

The identity does not protect against a miswired cable or a short between neighbouring contacts.

## Before layout

- J401: choose a shielded, unkeyed, right-angle jack and draw its footprint from the maker's drawing.
- Settle the parts marked "(select)" and confirm the order codes of F101, Q401 and Q402.
- Confirm the two VCAP pins of the STM32H503RBT6 in its datasheet (drawn with 2.2 uF each, per ST AN5711).
- Prove on an STM32H503 board that two serial ports, audio and transmit control fit the USB controller together, and
  that the audio clock can follow the computer.
- Check the cable identity windows and the K-plug and Radtel serial modes on real cables and radios.
- Measure receive and transmit levels on real radios. The figures on the audio sheet are calculated.

## Licence

The design files here are under [CERN-OHL-P-2.0](../../LICENSE-CERN-OHL-P).
