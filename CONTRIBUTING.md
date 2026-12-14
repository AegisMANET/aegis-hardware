# Contributing to aegis-hardware

Thanks for helping. This repository follows the rules of the main AegisMANET project, set
out in its [CONTRIBUTING.md](/blob/main/CONTRIBUTING.md): humanitarian scope only, no
export-controlled techniques, radio law kept intact, permissive dependency licences,
and the rules for AI-assisted contributions. Please read that page first.

For anything larger than a small fix, please open an issue first.

## Hardware and firmware specifics

- **Transmit safely on the bench.** Always transmit into a dummy load or through a
  rated attenuator, and never connect a PA output directly to an instrument. See
  [docs/test/README.md](docs/test/README.md).
- **Legal by default.** Firmware must keep the node inside licence-free limits unless an
  operator has enabled a licence profile at run time. Changes that relax band, power or
  duty-cycle limits need a cited rule.
- **Core logic belongs in aegismanet.** Routing, wire format, crypto and platform traits
  live in the aegismanet `no_std` crates. Firmware adds drivers and board support, and
  depends on those crates rather than copying them.
- **No `unsafe`** outside drivers and FFI, and every `unsafe` block gets a
  `// SAFETY:` comment.

Before opening a PR, run `cargo fmt --all -- --check` and `cargo build --release` in
`firmware/`, and `cargo test` in `tools/hil-harness/`.

## Developer Certificate of Origin

Every commit must be signed off under the
[Developer Certificate of Origin](https://developercertificate.org/) with
`git commit -s`. A CI check enforces it.

## Security issues

Please don't open public issues for vulnerabilities. See [SECURITY.md](SECURITY.md).
