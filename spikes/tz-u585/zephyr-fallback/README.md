# Fallback: Zephyr + TF-M on the B-U585I-IOT02A

Only needed if the decision rule in the spike plan trips: step 2 or 3 blocked for
more than about 5 days, or step 5 can't reach Stop2. Nothing here is built yet,
on purpose. It's the shortest path to a known-good TF-M + RTOS baseline to
compare against, and later the host for dtn-core through its C ABI.

Zephyr supports this board as a TF-M non-secure target
(`b_u585i_iot02a/stm32u585xx/ns`). Zephyr builds TF-M itself.

```sh
# one-time workspace (outside this repo)
python3 -m venv ~/zephyrproject/.venv && source ~/zephyrproject/.venv/bin/activate
pip install west
west init ~/zephyrproject && cd ~/zephyrproject && west update
west zephyr-export && west packages pip --install
west sdk install -t arm-zephyr-eabi

# PSA crypto sample on the NS side, TF-M on the secure side
cd ~/zephyrproject/zephyr
west build -p -b b_u585i_iot02a/stm32u585xx/ns samples/tfm_integration/psa_crypto

# Option bytes (TZEN=1, erase) come from TF-M's regression script, same as step 1.
# Same warning: going back to TZEN=0 needs ../tfm/flash.sh tz-off (erases flash).
build/tfm/api_ns/regression.sh
west flash
```

Logs come out on the ST-LINK VCP at 115200 baud.

If we do fall back, the plan is a Zephyr app that links `dtn-core` as a static
library through the C ABI (cbindgen header). Embassy stays on the non-TrustZone
dev boards.
