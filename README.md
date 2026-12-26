<p align="center">
  <img src="assets/ohmforge-logo.svg" alt="ohmforge" width="380">
</p>

<p align="center">
  <b>A deterministic, offline analog + AVR-firmware workbench.</b><br>
  One small Rust binary with a real SPICE-architecture solver — in your terminal, over SSH, or in your browser.
</p>

<p align="center">
  <a href="https://github.com/ohmforge/ohmforge/actions/workflows/ci.yml"><img src="https://github.com/ohmforge/ohmforge/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://crates.io/crates/ohmforge"><img src="https://img.shields.io/crates/v/ohmforge.svg" alt="crates.io"></a>
  <a href="#license"><img src="https://img.shields.io/badge/license-Apache--2.0-blue.svg" alt="License: Apache-2.0"></a>
  <img src="https://img.shields.io/badge/built%20with-Rust-dea584.svg" alt="Built with Rust">
  <img src="https://img.shields.io/badge/runs-terminal%20%2B%20WASM-ff9f1c.svg" alt="Terminal + WASM">
  <img src="https://img.shields.io/badge/no%20cloud-required-brightgreen.svg" alt="No cloud required">
</p>

---

ohmforge is an **analog circuit simulator built on a genuine MNA + Newton–Raphson SPICE-architecture engine**, with **AVR (ATmega328P) firmware co-simulation**, a bench of **virtual instruments**, and an **AI assistant** (an offline design-rule linter plus an early, solver-grounded live mode) — all in a single fast, dependency-light Rust binary that runs in your terminal, over SSH, or in the browser. It is **deterministic** (bit-for-bit reproducible on a given build), needs **no cloud, key, or license**, and is **Apache-2.0**.

> A breadboard, an oscilloscope, and a scriptable solver that boot in a terminal anywhere.

It is built for **teaching, reproducible CI, and hobby electronics** — not as a drop-in replacement for LTspice, ngspice, or Wokwi. The analog solver is deep and trustworthy for linear networks, DC bias, and learning; firmware co-sim centers on AVR, with experimental cores beyond it; and interop and the live AI are early. See [what works today](#what-works-today) for the honest scope of each.

## ⚡ Try it in 30 seconds

```sh
git clone https://github.com/ohmforge/ohmforge && cd ohmforge

cargo run -p ohmforge --bin of -- demo    # RC low-pass → transient → braille scope
cargo run -p ohmforge --bin of -- bode    # AC sweep → Bode plot, −3 dB at 1 kHz
cargo run -p ohmforge --bin of -- amp     # common-emitter BJT, op-point + color overlay
cargo run -p ohmforge --bin of -- cosim   # hand-assembled AVR program drives D13 → a simulated LED (19.4 mA)
cargo run -p ohmforge --bin of -- tui     # the live, dockable terminal UI
```

In the browser — **[▶ try the live demo](https://ohmforge.github.io/ohmforge/)** (no install), or build it yourself:

```sh
wasm-pack build crates/ohmforge-web --target web --out-dir www/pkg
# then serve crates/ohmforge-web/www/  — e.g.  python3 -m http.server -d crates/ohmforge-web/www
```

ohmforge installs two commands: **`of`** (the workbench CLI — the subcommands above) and **`eesh`** (drops straight into the scriptable shell REPL).

New here? → **[getting-started tutorial](docs/tutorials/getting-started.md)**.

## Who it's for

| | |
|---|---|
| **Students & educators** | A deterministic engine (bit-for-bit reproducible on a given build) you can trust for autograding, plus an offline no-key design-rule linter that runs in a browser tab. The device models are textbook-level — ideal for teaching the fundamentals. |
| **Makers & hobbyists** | Co-simulate AVR (ATmega328P) programs against a real solved circuit — the MCU reads an analog node through its ADC and drives a pin back. Hand-assembled and purpose-built programs work today (incl. multiply + `LPM`); a stock Arduino sketch isn't verified yet — see [what works today](#what-works-today). |
| **Reproducible-CI users** | Scriptable, deterministic analog + AVR co-sim you can gate in CI. No cloud, no license server, runs over SSH. |

## Your first circuit (`eesh`)

```text
add V1 in gnd 5          # a 5 V source from node `in` to ground
add R1 in out 1k
add C1 out gnd 1u
probe out
run tran 5m              # transient; also: run op · ac · dc · noise · mc · tf
show                     # render the braille scope
set R1.value 2k          # retune a component and re-solve
```

Scripts are plain `.eesh` files — see [`examples/`](examples/README.md). Pipe one in: `cat examples/tutorial/rc_lowpass.eesh | cargo run -p ohmforge --bin of`.

## What works today

This is the honest scope. Some parts are **deep** (the analog solver); others are **early or experimental**, and are marked as such — ohmforge grows its depth through contributors (see [Contributing](#contributing)).

- **Analog solver (deep)** — a genuine Modified Nodal Analysis + Newton–Raphson engine with real SPICE architecture: per-device re-linearization, dual dv/di convergence with gmin / source-stepping continuation aids, and a reusable fill-reducing sparse LU (minimum-degree ordering) in the hot loop, plus multithreaded analyses. Analyses include DC operating point, DC sweep, AC/Bode, transient (adaptive timestep), noise, Monte-Carlo, pole-zero and transfer-function (`.TF`), and 2-port S-parameters. **Trustworthy for linear networks, DC bias, and teaching.**
- **Device models (textbook-level)** — diode (`IS/N/RS`), Ebers-Moll BJT, and level-1 MOSFET. These are the classic textbook models: **capacitance-free, no Early effect, resistor-only noise.** That makes them excellent for DC and for learning, but it means **AC / transient / noise results on transistors are not yet quantitatively trustworthy** (no device capacitances ⇒ no Miller effect, no finite bandwidth). Richer models are the top contributor priority.
- **MCU firmware co-simulation** — **AVR (ATmega328P)** is the focused, working target: GPIO/timers/PWM/ADC/USART/SPI/I²C/interrupts in **lockstep analog↔firmware co-simulation**, where the MCU reads a real solved analog node through its ADC and drives a pin back. AVR instruction coverage includes the multiply family (`MUL`/`MULS`/`FMUL`…) and `LPM`, but `SPM`/`SLEEP`/`WDR` aren't modelled and there is **no ELF loader** (Intel HEX / raw images only), so a stock avr-libc/Arduino sketch is **not yet verified to run** — today's examples are hand-assembled or purpose-built. **Experimental / partial** cores exist for ARM Cortex-M (RP2040 / STM32) and Xtensa (ESP32), but they are early subsets running hand-assembled programs, not stock compiled firmware. Separately, the `ohmforge-devices` library crate offers **sensor & actuator models** (thermistor, photoresistor, pot, DC motor, servo, stepper) — exercised today via MCU co-simulation rather than a CLI command. There's also an event-driven digital kernel + HDL-lite.
- **Instruments & UI** — oscilloscope, DMM, function generator, PSU; logic analyzer with UART/SPI/I²C decode; Bode/FFT; Smith chart + eye diagram; breadboard view; a dockable TUI with live overlay, component tuning, current-flow animation, transient playback, and mouse-driven schematic capture.
- **Interop** — SPICE netlists (incl. `.model` devices), VCD/CSV, BOM, and a lossless native project format. **KiCad is import-only; Fritzing is export-only.**
- **AI assistant** — an **offline, no-key** mode is the solid part: a design-rule linter, value calculators, a parts index, and an autograder, all running with no network. A **live** mode (opt-in `http` feature) offers grounded Q&A over a real DC solve; its self-verify loop is a genuine primitive but is **early** — it currently reads a narrow DC measurement surface, so treat it as a preview, not a finished copilot.
- **Browser** — a WASM build of the deterministic core with an in-page editor, a drag-and-drop schematic canvas, a runnable example gallery with live component tuning, and shareable-session links.

Current release: **v0.9.1** (on [crates.io](https://crates.io/crates/ohmforge)). The whole workspace stays green in CI — `clippy -D warnings`, `wasm32` builds of the core + `ohmforge-web`, `-D warnings` docs, plus a RUSTSEC audit gate and fuzz/property tests. For what's deep vs. early and where it's headed, see [`docs/ROADMAP.md`](docs/ROADMAP.md).

## The AI assistant

```sh
# Offline — no key, no network. Design-rule review of a circuit:
printf 'add V1 in gnd 5\nadd R1 in out 1k\nadd D1 out gnd\n' | cargo run -p ohmforge --bin of -- review

# Live (early) — grounded Q&A over a real DC solve:
export ANTHROPIC_API_KEY=sk-...          # optional: EE_BASE_URL / ANTHROPIC_BASE_URL for a proxy
cargo run -p ohmforge --features http --bin of -- ask "design a 5 V to 3.3 V divider and check it"
```

The **offline** mode (the linter, calculators, parts index, grader) is the dependable path and needs no key. The **live** mode answers questions grounded in a real DC solve and can check a result against the engine — a real primitive, but early: it reads a narrow measurement surface today, so take its answers as a starting point, not ground truth.

The live transport is behind the opt-in `http` feature, so the default build (and the WASM core) pull **no network or TLS stack**. The `http` feature needs a recent stable Rust (~1.82+, for its TLS/Unicode dependencies); the default, dependency-free build keeps the project's 1.79 MSRV. See [`docs/guide/ai-copilot.md`](docs/guide/ai-copilot.md).

## Install

From crates.io (stable Rust; see [`rust-toolchain.toml`](rust-toolchain.toml)):

```sh
cargo install ohmforge                         # installs `of` and `eesh`
```

Or from a checkout of this repo:

```sh
cargo install --path crates/ohmforge
```

## Workspace

A Cargo workspace of focused crates — the compute core (`ohmforge-core`, `ohmforge-sim`) is **dependency-free, `wasm32`-clean, and deterministic**:

| Crate | What it is |
|---|---|
| [`ohmforge-core`](crates/ohmforge-core) | circuit graph + core types (dep-free, wasm-clean) |
| [`ohmforge-sim`](crates/ohmforge-sim) | MNA + Newton analog / mixed-signal engine (dep-free, wasm-clean) |
| [`ohmforge-digital`](crates/ohmforge-digital) | event-driven digital kernel + HDL-lite |
| [`ohmforge-mcu`](crates/ohmforge-mcu) | MCU cores (AVR; experimental ARM/Xtensa) + co-sim |
| [`ohmforge-devices`](crates/ohmforge-devices) | composite device subcircuits |
| [`ohmforge-instruments`](crates/ohmforge-instruments) | scope / DMM / funcgen / PSU / logic analyzer / Bode-FFT |
| [`ohmforge-fmt`](crates/ohmforge-fmt) | SPICE / KiCad / VCD / CSV / Fritzing / BOM / project I/O |
| [`ohmforge-tui`](crates/ohmforge-tui) | the terminal UI |
| [`ohmforge-shell`](crates/ohmforge-shell) | the `eesh` command language + REPL |
| [`ohmforge-ai`](crates/ohmforge-ai) | the AI assistant (offline linter/calculators + opt-in live) |
| [`ohmforge`](crates/ohmforge) | the `of` / `eesh` binary |
| [`ohmforge-web`](crates/ohmforge-web) | WASM bindings + browser app |

## Documentation

**[`docs/README.md`](docs/README.md) is the hub.**
- **Tutorial:** [getting started](docs/tutorials/getting-started.md) · runnable [`examples/`](examples/README.md)
- **Guides:** [simulation](docs/guide/simulation.md) · [emulation & co-sim](docs/guide/emulation.md) · [view & instruments](docs/guide/view.md) · [AI assistant](docs/guide/ai-copilot.md) · [formats](docs/guide/formats.md)
- **Design:** [`ARCHITECTURE.md`](docs/ARCHITECTURE.md) · [`FEATURES.md`](docs/FEATURES.md) · [`SHELL.md`](docs/SHELL.md) · [`ROADMAP.md`](docs/ROADMAP.md)

## Contributing

Contributions welcome! Please read [`CONTRIBUTING.md`](CONTRIBUTING.md) (we use **DCO** sign-off — `git commit -s`) and our [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md). Security reports: [`SECURITY.md`](SECURITY.md).

## License

Licensed under the **[Apache License 2.0](LICENSE-APACHE)**. Contributions are accepted under the same license.

The **ohmforge** name and logo are trademarks of the project maintainers — see [`TRADEMARK.md`](TRADEMARK.md). The code is free; the brand is protected.
