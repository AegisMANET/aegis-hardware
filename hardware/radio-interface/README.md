# One-cable USB radio interface

A USB box that connects a computer running AegisMANET to an off-the-shelf radio. One RJ50 (10P10C) jack carries audio,
transmit control and serial data together, so each radio needs one cable for both operating and programming.
The radio side is electrically isolated from the computer.

**Status: draft schematic, revision A0.** Nothing has been built, simulated or measured. There is no board layout and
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

## Before layout

- J401: choose a shielded, unkeyed, right-angle jack and draw its footprint from the maker's drawing.
- Settle the parts marked "(select)" and confirm the order codes of F101, Q401 and Q402.
- Confirm the two VCAP pins of the STM32H503RBT6 in its datasheet (drawn with 2.2 uF each, per ST AN5711).
- Prove on an STM32H503 board that two serial ports, audio and transmit control fit the USB controller together, and
  that the audio clock can follow the computer.
- Measure receive and transmit levels on real radios. The figures on the audio sheet are calculated.

## Licence

The design files here are under [CERN-OHL-P-2.0](../../LICENSE-CERN-OHL-P).
