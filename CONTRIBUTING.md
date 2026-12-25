# Contributing to ohmforge

Thanks for your interest in ohmforge — a deterministic, offline analog + AVR-firmware workbench in Rust. The hard core (a real MNA + Newton–Raphson analog solver) is solid; where the project grows is **depth**: richer device models, more firmware coverage, verification against external oracles, and polish. If you like Rust, numerical methods, emulation, or EE, there's a clean, well-tested codebase and plenty of well-scoped work. The honest map of what's deep vs. early lives in [`docs/ROADMAP.md`](docs/ROADMAP.md).

## Build and test in a few minutes

You need a stable Rust toolchain (see [`rust-toolchain.toml`](rust-toolchain.toml); the supported minimum is `rust-version` in `Cargo.toml`).

```sh
git clone https://github.com/ohmforge/ohmforge && cd ohmforge

cargo run -p ohmforge --bin of -- demo    # see it work: RC low-pass → transient → braille scope
cargo test --workspace                     # run the test suite
```

If you have [`just`](https://github.com/casey/just), the one command CI runs is:

```sh
just check                                 # fmt + clippy -D warnings + tests + docs
```

Without `just`, the equivalent is `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo doc --no-deps`.

## How to contribute

1. For anything non-trivial, **open an issue first** (or comment on an existing one) so we can agree on the approach — it saves everyone a round of rework.
2. Branch, implement, and **add a test** for what you change. A new user-visible feature should ship with an example and a `help` entry.
3. Make sure `just check` (or the cargo equivalents above) is green locally.
4. Open a PR with a clear description; sign off your commits (see [DCO](#developer-certificate-of-origin-dco) below).

Good first areas are tutorials, more examples and docs, offline-linter rules, and instrument/UI polish. Meatier work — device capacitances and Early effect (to make AC/transient on transistors trustworthy), an ngspice differential-test harness, AVR `MUL`/`LPM` so more avr-libc sketches run, and Cortex-M peripherals — is where the project most wants help. See [`docs/ROADMAP.md`](docs/ROADMAP.md) for the fuller picture.

## Ground rules

- **Green means green.** Every PR keeps `cargo test --workspace` passing and adds a test for what it claims.
- **Keep the core deterministic and pure.** No I/O, clock, or unseeded randomness in `ohmforge-core` / `ohmforge-sim` — bit-for-bit reproducibility is a core promise. These crates must also stay dependency-free and `wasm32`-clean.
- **Be honest about scope.** Advertise a capability when it's real, not when it's planned; if something is partial or experimental, say so in the docs and the code.
- **Docs land with features.** A user-visible feature ships with an example and a `help` entry.

## Licensing

By contributing you agree that your contributions are licensed under the **Apache License 2.0** (see [`LICENSE-APACHE`](LICENSE-APACHE)), matching the rest of the project.

## Developer Certificate of Origin (DCO)

ohmforge uses the [Developer Certificate of Origin](https://developercertificate.org/) (DCO) to certify that you wrote, or otherwise have the right to submit, the code you contribute. It is lightweight: no paperwork, just a sign-off line on each commit.

**Sign off every commit** by adding a `Signed-off-by` trailer with your real name and email:

```text
Signed-off-by: Jane Developer <jane@example.com>
```

The easiest way is to pass `-s` to git:

```sh
git commit -s -m "fix: correct the AC sweep corner frequency"
```

By signing off you agree to the DCO (reproduced below):

> **Developer Certificate of Origin 1.1** — By making a contribution to this project, I certify that: (a) the contribution was created in whole or in part by me and I have the right to submit it under the open source license indicated in the file; or (b) the contribution is based upon previous work that, to the best of my knowledge, is covered under an appropriate open source license and I have the right under that license to submit that work with modifications; or (c) the contribution was provided directly to me by some other person who certified (a), (b) or (c) and I have not modified it. (d) I understand and agree that this project and the contribution are public and that a record of the contribution (including all personal information I submit with it, including my sign-off) is maintained indefinitely and may be redistributed consistent with this project and the open source license(s) involved.

The DCO is our bar today. A **Contributor License Agreement (CLA)** may be introduced before accepting large external contributions as the project's governance matures (see [`GOVERNANCE.md`](GOVERNANCE.md)); if that happens it will be announced here with clear instructions. For now, a DCO sign-off is all that is required.

## Code of conduct

Be kind and constructive. Assume good faith. This is a learning-first project — questions are welcome. All participation is governed by our [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).

## More

- **Questions / where to get help:** [`SUPPORT.md`](SUPPORT.md)
- **How the project is run and how to become a maintainer:** [`GOVERNANCE.md`](GOVERNANCE.md)
- **Reporting a security issue:** [`SECURITY.md`](SECURITY.md)
- **Name and logo usage:** [`TRADEMARK.md`](TRADEMARK.md)
- **Release history:** [`CHANGELOG.md`](CHANGELOG.md)
