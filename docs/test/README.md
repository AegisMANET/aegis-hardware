# Hardware test setups and procedures

This directory holds bench setups and step-by-step procedures for building, verifying
and pre-compliance testing AegisMANET nodes. It is the hardware counterpart of a
deployment runbook. The reference node uses Semtech **LR2021** and TI **CC1200**
transceivers, a Skyworks **SKY66420-11** front end and a Mitsubishi **RA07M** power
amplifier.

| Document | Purpose | Status |
|---|---|---|
| [bench-rf-low-cost.md](bench-rf-low-cost.md) | Low-cost RF bench for design work and pre-compliance | Ready |
| [proc-lpf-sweep.md](proc-lpf-sweep.md) | Low-pass filter sweep (VNA S21/S11) | Placeholder |
| [proc-pa-harmonics.md](proc-pa-harmonics.md) | PA harmonic and spur check | Placeholder |
| [proc-power-detector-cal.md](proc-power-detector-cal.md) | Power-detector calibration | Placeholder |
| [proc-ble-range.md](proc-ble-range.md) | BLE phone-to-node range test (1M vs LE Coded S=8) | Placeholder |

## Safety and legality

- Always transmit into a dummy load or through a rated attenuator on the bench.
- Never connect a PA output directly to an instrument.
- Respect RF exposure limits.
- Over-the-air tests only within licence-free limits, or under a valid amateur licence
  for that band and location.

## Conventions

Each procedure has these sections:

- **Purpose**
- **Equipment**
- **Setup**
- **Steps**
- **Pass criteria**
- **Record**: results go in a dated log with board serial, firmware version and
  instrument settings.
