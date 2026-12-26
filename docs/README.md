# ohmforge documentation

The hub for everything written about `ohmforge` — a deterministic, offline,
scriptable, single-binary electronics workbench: a real MNA/Newton analog
simulator, AVR firmware co-simulation, virtual instruments, a scriptable shell, a
solver-grounded AI assistant, and a browser build. Built for learning,
reproducible CI, and hobby electronics — not as a drop-in replacement for
LTspice/ngspice/Wokwi. New? Start with the tutorial, then dip into the guide for
whatever you're doing.

**Status:** v0.9.1. Licensed **Apache-2.0**; contributions under the
[DCO](../CONTRIBUTING.md) sign-off. Source:
<https://github.com/ohmforge/ohmforge> · live demo:
<https://ohmforge.github.io/ohmforge/>.

**What's deep vs. what's early.** The analog solver — MNA + Newton–Raphson +
gmin/source-stepping continuation + a reusable fill-reducing sparse LU, feeding a
full analysis matrix — is genuinely solid and is the project's foundation. AVR
(ATmega328P) firmware co-simulation is real and usable. Everything else is
earlier: the device models are textbook-level (so AC/transient/noise on
transistors is not yet trustworthy), the ARM Cortex-M and Xtensa cores are
experimental/partial, and the live AI loop is an early primitive. See
[`ROADMAP.md`](ROADMAP.md) for the honest where-we-are and where contributors can
help.

**Two binaries** ship from the `ohmforge` crate: **`of`**, the umbrella CLI
(`of demo|bode|amp|cosim|view|tui`, the offline no-key `of review`/`of drc`
assistant, and the live `of ask` behind `--features http`), and **`eesh`**, the
shell REPL. From source, name the binary explicitly —
`cargo run -p ohmforge --bin of -- <cmd>` or `cargo run -p ohmforge --bin eesh` —
since the crate builds both.

## Learn by doing
- **[Tutorial: getting started in `eesh`](tutorials/getting-started.md)** — build a circuit, run an operating point and a transient, read the braille scope and the op-point overlay, then script it with loops and replay.
- **[Runnable examples](../examples/README.md)** — worked circuits you can run right now: analog ([`examples/analog`](../examples/analog/README.md)), MCU + co-simulation ([`examples/mcu`](../examples/mcu/README.md)), and file formats ([`examples/formats`](../examples/formats)).
- **[In the browser (WebAssembly)](../crates/ohmforge-web/README.md)** — build the engine to WASM and run a sim on a web page (`ohmforge-web`).

## Guides (how things work, for users)
- **[Simulation engine](guide/simulation.md)** — the genuine MNA/Newton SPICE-architecture core: MNA stamping, the solve (dense + a reusable fill-reducing sparse path), Newton–Raphson + convergence aids, companion models, and every analysis (op · transient/adaptive + fixed-step · AC · noise · DC/parametric sweep · Monte-Carlo · transfer function/pole-zero · 2-port S-parameters), plus transformers and transmission lines. The device models are textbook-level (level-1 MOSFET, Ebers–Moll BJT, capacitance-free), so this is excellent for linear networks, DC bias, and teaching — but AC/transient/noise numbers off a transistor are not yet trustworthy.
- **[Emulation & co-simulation](guide/emulation.md)** — the AVR (ATmega328P / Uno) firmware co-simulation that's the real deal, plus the experimental/partial ARM Cortex-M (RP2040, STM32-class) and Xtensa (ESP32) cores; peripherals, firmware loading, the `PinIo` pin↔net bridge, the mixed-signal boundary, and the lockstep co-sim loop (`of cosim`).
- **[The view & instruments](guide/view.md)** — the interactive `of tui` (with schematic capture and a breadboard view), the scope (trigger/cursors), DMM, function generator, PSU, Bode/spectrum/FFT, the logic analyzer with UART/SPI/I²C decode, and the RF panels (Smith chart, eye diagram).
- **[AI assistant](guide/ai-copilot.md)** — the offline no-key design-rule linter + value calculators + parts index (always reachable), early grounded Q&A over a real DC solve, the verify loop (a real primitive, not yet a finished shipped feature), the mockable transport, and runtime secrets.
- **[File formats](guide/formats.md)** — the netlist, native project, SPICE (with `.model` cards + a vendor catalog), KiCad import (import-only), Fritzing + BOM export (export-only), and VCD/CSV waveform export (with the `m`-vs-`meg` gotcha).

## Design & reference
- [`ARCHITECTURE.md`](ARCHITECTURE.md) — crates, the simulation core, co-simulation, the TUI, and the cross-cutting design decisions.
- [`FEATURES.md`](FEATURES.md) — the full feature catalog.
- [`SHELL.md`](SHELL.md) — the `eesh` language (with an "Implemented today" section vs. the design target).
- [`AI.md`](AI.md) — the AI assistant's design and guardrails.
- [`ROADMAP.md`](ROADMAP.md) — where the project is deep vs. early, and where contributors can help.
- [`audit-tasks.md`](audit-tasks.md) — agent-actionable pre-launch audit backlog with acceptance criteria.

## Internal history (not a status board)
These are the project's early planning artifacts, kept for history. They are **not**
a live status source — [`ROADMAP.md`](ROADMAP.md) is the honest current picture.
- [`plan/README.md`](plan/README.md) — the worktree-per-track development model and inter-track contracts.
- Per-track design docs: [sim-core](plan/track-sim-core.md) · [boards](plan/track-boards.md) · [ui-shell](plan/track-ui-shell.md) · [ai-fmt](plan/track-ai-fmt.md).
- Early milestone/checkpoint planning: [`plan/CHECKPOINTS.md`](plan/CHECKPOINTS.md), [`plan/M1-PLAN.md`](plan/M1-PLAN.md), [`plan/M2-PLAN.md`](plan/M2-PLAN.md).
