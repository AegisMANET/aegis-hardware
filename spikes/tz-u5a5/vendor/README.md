# Vendored embassy-stm32 0.6.0 (patched)

Unmodified crates.io `embassy-stm32` 0.6.0 plus two upstream fixes backported
into `src/low_power.rs` only (diff against the crates.io copy to see them):

- embassy-rs/embassy 84d5b2c55 "stm32/stop: fix stop entry logic": when
  `pause_time()` fails, do not set SLEEPDEEP (0.6.0 entered Stop with no
  wake-up armed and never woke); `isb; dsb` after WFI.
- embassy-rs/embassy bbe95325f "recover rcc config on exit_stop() for u5/u3":
  on U5, restore RCC and re-initialise the TIM time driver after Stop2.

Drop this directory once a released embassy-stm32 contains both.

Local diagnostic addition (not upstream, safe to drop): `low_power::stop_stats()`
returns counters of Stop entries, wake-ups and PWR_SR.STOPF-confirmed exits.

Local TrustZone addition (not upstream yet), `src/rcc/u5.rs`: if
RCC_SECCFGR.MSISEC is set (the secure image owns MSI), skip MSIS/MSIK setup
and trust `config.rcc.msis/msik`; non-secure reads of those RCC bits return 0,
so the MSISRDY wait would hang (found in tz-u585 step 3). An upstream
candidate, together with OCTOSPIM port selection for OCTOSPI2 and a GPDMA
request for OCTOSPI2 on the U5.
