# Low-cost RF bench

This bench is enough for design work and pre-compliance testing. It is **not** enough for
formal certification.

| Item | Use | Notes |
|---|---|---|
| NanoVNA-H4 or LiteVNA | Measure low-pass filter response, matching networks and antenna SWR | Covers most of the filter risk |
| tinySA Ultra | Spectrum analyser to about 5 GHz; checks harmonics and spurs at real power | Always behind an attenuator |
| 30 to 40 dB attenuator, rated 10 W or more | Protects instruments from PA output | Check rating against the PA's maximum output |
| Dummy load, rated 10 W or more | Terminates the PA during transmit tests | |
| RF power meter | Calibrates the power detector the firmware relies on | |

For formal emissions measurement, rent calibrated equipment or use an accredited test lab.
