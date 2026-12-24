# aegis-hardware

Reference node hardware and firmware for [AegisMANET](https://github.com/AegisMANET/aegismanet),
a delay-tolerant radio mesh for humanitarian disaster response.

The protocol, routing core (`dtn-core`), simulator, desktop daemon and drivers for
off-the-shelf radios live in the `aegismanet` repository. This repository holds what is
specific to the AegisMANET reference node: its design, its firmware and its bench tests.

| Path | Contents |
| --- | --- |
| [docs/reference-node.md](docs/reference-node.md) | Reference node design |
| [docs/firmware-platform.md](docs/firmware-platform.md) | Firmware platform check (Embassy vs Zephyr) and the TrustZone plan |
| [docs/test/](docs/test/README.md) | RF bench setup and test procedures |
| [hardware/radio-interface/](hardware/radio-interface/README.md) | USB radio interface for off-the-shelf radios: draft schematic |
| [firmware/](firmware/README.md) | Embassy firmware workspace (`hil-node`, `hil-common`) |
| [tools/hil-harness/](tools/hil-harness) | Host controller for the wired hardware-in-the-loop bench |
| [spikes/](spikes) | TrustZone experiments on the STM32U585 and STM32U5A5 |

## Dependency on aegismanet

The firmware and `hil-harness` use the `no_std` core crates (`am-types`, `am-platform`,
`am-transport-serial`, `dtn-core`, ...) as git dependencies pinned to one revision of
aegismanet, so a build works on any machine and in CI without a second checkout.

To work on both repositories at once, build against a sibling checkout at
`../aegismanet` instead:

```sh
cp .cargo/aegismanet-local.toml.example .cargo/aegismanet-local.toml   # once; git-ignored
cd firmware && cargo build --release --config ../.cargo/aegismanet-local.toml
cd tools/hil-harness && cargo build --config ../../.cargo/aegismanet-local.toml
```

The override replaces every aegismanet crate in the graph, so the two never mix. Do not
commit `Cargo.lock` changes made while it is active. To move to a newer aegismanet,
change the pinned revision in `firmware/Cargo.toml` and `tools/hil-harness/Cargo.toml`
and run `cargo update`.

The TrustZone spikes patch `embassy-stm32` from the copy vendored in
`spikes/tz-u5a5/vendor/`. `spikes/tz-u585/step3-ns-main` alone builds against a sibling
`../embassy` checkout.

## Licence

Hardware design files (schematics, PCB layouts, BOMs, mechanical drawings and other
board sources) are licensed under the CERN Open Hardware Licence Version 2 - Permissive
([LICENSE-CERN-OHL-P](LICENSE-CERN-OHL-P)), SPDX `CERN-OHL-P-2.0`.

Firmware, tools and documentation are licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT licence ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for
inclusion in the work by you, as defined in the Apache-2.0 licence, shall be licensed as
above (hardware design files under CERN-OHL-P-2.0, everything else dual licensed),
without any additional terms or conditions.

## Contributing and security

See [CONTRIBUTING.md](CONTRIBUTING.md), [SECURITY.md](SECURITY.md) and the
[Code of Conduct](CODE_OF_CONDUCT.md).
