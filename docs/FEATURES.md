# Feature catalog

What `ohmforge` does today, at **v0.9.1**. Every capability below is backed by
code and tests unless it is explicitly flagged *not yet wired*. For an honest
read on what is deep (the analog solver) vs. what is early or experimental (MCU
beyond AVR, the live AI loop, some interop), and where contributors can help, see
[`ROADMAP.md`](ROADMAP.md).

This catalog is deliberately specific about the edges. A handful of items are
marked **⚠ not yet wired** (designed for but not implemented), and the device
models, the non-AVR MCU cores, and the live AI loop carry explicit notes on how
far they actually go — so you can always tell the shipped surface from the plan.

---

## 1. Circuit simulation

The engine is a genuine **MNA + Newton–Raphson SPICE-architecture** solver — the
hard, valuable core, and it is done well. The device models on top of it are
**textbook-level** (level-1 MOSFET with body tied to source, Ebers–Moll BJT, no
device capacitances, no Early effect, resistor-thermal noise only). That makes it
**excellent for linear networks, DC operating-point/bias, DC sweeps, and
teaching** — but **AC, transient, and noise results off a *transistor* are not
yet trustworthy** (no capacitances means no Miller effect, no fT, infinite
bandwidth). Nothing here has been differentially validated against ngspice yet;
treat model-fidelity numbers as self-consistent, not externally verified. Richer
device models are the top contributor opportunity — see [`ROADMAP.md`](ROADMAP.md).

- Passives & sources: resistor, capacitor, inductor, DC/sine/pulse sources,
  independent current sources, ground.
- DC operating point and time-domain **transient** — an error-controlled
  **adaptive** timestep by default, or a **fixed step** (which samples sine/PWM
  stimuli the adaptive driver would stride past).
- Nonlinear devices: **diode** (Shockley, with `IS`/`N`/`RS` model parameters),
  **BJT** (NPN/PNP, Ebers–Moll), **MOSFET** (N/P, level-1), solved by
  **Newton–Raphson** with `gmin`/source-stepping and SPICE junction limiting —
  non-convergence is surfaced in plain language (which node/device stalled).
- Analyses: **DC sweep**, **AC/Bode**, **parametric sweep**, **noise**
  (resistor thermal), **Monte-Carlo** with per-component tolerances and a
  reproducible seed, **transfer function / pole-zero** (`.TF`-style), and
  **2-port S-parameters** (with a Smith-chart readout).
- **Controlled sources**: VCVS (`E`), VCCS (`G`), CCVS (`H`), CCCS (`F`) — the
  ideal-op-amp and sensing building blocks.
- **Transformers / mutual inductance** via `Circuit::couple(l1, l2, k)` (robust
  at the ideal `k = 1`), in transient **and** AC.
- **Transmission lines** (lossless Branin + lossy) in the fixed-step transient
  and AC paths.
- **Thermal-aware** models: a circuit operating temperature and per-part
  temperature coefficients (`tempco`) feed the device models.
- **Switch-mode power**: buck/boost topologies driven by PWM sources.
- Composite **device subcircuits** expanded over the primitives (no bespoke
  solver nodes): op-amp macro-model, analog switch, relay.
- **Solver**: dense Gaussian elimination with partial pivoting for small
  systems, automatically switching to a **KLU-class sparse** path (fill-reducing
  ordering + reusable symbolic factorization) above a size threshold. An opt-in
  native `parallel` feature fans independent analyses (Monte-Carlo samples,
  sweep points) across OS threads with bit-identical results.

## 2. Digital & mixed-signal

- Logic primitives: gates, D/JK flip-flops, latches, counters, shift registers,
  mux/decoder — event-driven, with multi-valued logic (`0/1/X/Z`) and
  configurable propagation delays.
- **HDL-lite**: define a custom logic block from a **truth table**, a Boolean
  **expression** over named inputs, a read-only **ROM**, or a writable **RAM**.
- **Tri-state buses**: multiple tri-state drivers wired together resolve like
  real hardware (one driver → its value, contention → `X`).
- Mixed-signal **boundary elements**: A/D and D/A with configurable thresholds
  (Schmitt hysteresis), Thévenin drive strength, and slew limiting.
- Protocol **decoders** on logic-analyzer channels: UART, SPI, I²C.

## 3. Microcontrollers & boards

The real, usable target here is **AVR**. The ARM Cortex-M and Xtensa cores are
**experimental and partial** — they run hand-assembled test programs, not stock
compiled firmware. There is **no ELF loader**, so every firmware image is raw
binary or Intel HEX.

- **AVR — Arduino Uno / Nano / Mega** (ATmega328P/2560): the common instruction
  subset — the register/immediate ALU ops, loads/stores, bit ops, branches and
  calls — with GPIO / Timer0+Timer1 / Fast-PWM / 10-bit ADC / USART-TX. This is
  the genuine co-sim nucleus, including the multiply family and `LPM`.
  **Caveat:** `SPM`/`SLEEP`/`WDR` are not modelled and a *stock avr-libc /
  Arduino sketch has not been verified end-to-end yet* — the worked examples
  are hand-assembled or purpose-built. A compiled-sketch regression fixture is
  the next step (see [`ROADMAP.md`](ROADMAP.md), [`audit-tasks.md`](audit-tasks.md)).
- **Raspberry Pi Pico** (RP2040, Cortex-M0+ / ARMv6-M) with SIO GPIO —
  **experimental**: a broad ARMv6-M decode, but peripheral-starved (no real
  XIP/boot2 memory map, limited peripherals), so it cannot hold a real Pico
  image.
- **STM32-class** Cortex-M3/M4 (Thumb-2) core and board — **experimental**,
  exercised by hand-assembled blink tests.
- **ESP32** (Xtensa LX6) — **early/partial**: a small subset (~two dozen
  instructions) on the flat **CALL0** ABI, not the windowed default the ESP-IDF
  toolchain emits, so it **cannot execute a real ESP32 binary**. Present as a
  foundation to build on, not a usable ESP32 emulator.
- **Co-simulation**: firmware drives the simulated circuit and reads simulated
  node voltages through the ADC/input pins. Closed-loop (ADC → firmware → GPIO)
  and external/pin-change interrupts are modelled. Solid on AVR today.
- Firmware loading: prebuilt **Intel HEX** and raw binary; compile a sketch via
  a **detected external toolchain** (`avr-gcc`/`avr-objcopy` or `arduino-cli`) —
  which still only produces something runnable within the AVR instruction subset
  above.
- ⚠ Not yet wired: **ELF** firmware loading (recognised, returns
  `UnsupportedFormat`); a firmware **debug view** (registers/memory/disassembly,
  breakpoints) in the TUI; drop-in display/sensor module blocks beyond the
  sensor/actuator models in §3-bis.

### 3-bis. Sensor & actuator models

A model library in the `ohmforge-devices` crate (built over the circuit
primitives, no bespoke solver nodes), exercised today through the MCU co-sim
bridge rather than a dedicated CLI command:

- NTC **thermistor** (β / Steinhart), **photoresistor** (LDR),
  **potentiometer** (linear wiper), **DC motor** (back-EMF + mechanical time
  constant), **servo** (pulse-width → angle), **stepper** (step → position).

## 4. Virtual instruments

- Voltage/current **probes** on any node/branch.
- **Oscilloscope**: multi-channel, timebase, edge/level trigger, cursors
  (Δt / 1/Δt / Δv), math channels (A−B, A+B, A·B, **FFT**).
- **Multimeter**: DC volts, true RMS, peak-to-peak, frequency.
- **Function generator**: sine / square / triangle / pulse with amplitude,
  frequency, offset, duty, phase.
- **Bench power supply**: programmable, current-limited, with the CV/CC
  crossover.
- **Logic analyzer** with UART/SPI/I²C protocol decode.
- **Bode / spectrum** analyzer; **FFT** from the scope.
- **RF panels**: a **Smith chart** (Γ/S11) and an **eye diagram** (fold a
  bitstream / periodic signal).
- **Dataflow patcher**: wire processing blocks (Gain/Offset/Abs/Clamp/Limit/
  Add/Sub/Mul/Filter/Rms/Mean/Peak/Log) into reusable virtual instruments, plus
  pass/fail **test sequences**; an instrument/block plugin surface lets custom
  blocks compose with the built-ins.

## 5. Visualization & "seeing" circuits

- ASCII/Unicode **schematic view** with named nodes.
- **Live op-point overlay**: colour nodes by voltage directly on the schematic.
- High-res **braille waveform** plots; stacked multi-channel.
- **Breadboard view**: render the circuit as a breadboard layout.
- Bode plots, phase, eye-diagram and Smith-chart views.
- **Visual schematic capture**: mouse place/move/wire on a grid canvas in the
  TUI, and a drag-and-drop canvas in the browser.
- ⚠ Not yet wired: schematic/waveform export to **SVG/PNG** (waveforms export to
  CSV/VCD today — see §9).

## 6. The shell (`eesh`)

- REPL: build/wire/probe/run circuits by command; tab-completion, history,
  inline `help`.
- Engineering-notation values (`4k7`, `1u`, `2n2`, `1meg`) and typed units.
- **Scripting**: pipe a `.eesh` file on stdin — `#` comments, `set <var>`,
  `$vars`, and `repeat … { }` loops run through the embedded engine, which
  expands to a flat command list for **deterministic replay**.
- Session **snapshots/undo**, named **checkpoints**, and `save`/`load` of the
  whole session.
- Full command reference in [`SHELL.md`](SHELL.md).

## 7. AI assistant

The honest shape: a solid **offline, no-key** surface that's always reachable,
plus an **early** live path and a set of **real verify primitives** that aren't
yet wired into first-class commands.

- **Offline design-rule linter + calculators + parts index** (no key, no
  network, always on): a deterministic design-rule review / DRC
  (`of review` / `of drc`), value calculators (Ohm / divider / RC corner /
  current-limit resistor), rule-based debug checks, and canned explanations over
  the local parts index.
- **Ask (live, early)**: grounded Q&A over a **real DC operating-point solve** —
  the figures the model quotes are read back from an actual solve, not guessed.
  Reachable via `of ask` behind `--features http` + `ANTHROPIC_API_KEY`
  (routable via `EE_BASE_URL`/`ANTHROPIC_BASE_URL`). The live measurement surface
  is still narrow (reads node voltages); widening it is a contribution area.
- **The verify loop — a real primitive, not a finished shipped feature.** The
  Design / Debug / Firmware modes exist as **library APIs**: Design stages a
  netlist patch, scratch-applies it to a clone, re-simulates, and checks it
  against a spec before presenting; Debug localizes the most-likely faulty part
  from a real re-solve; Firmware emits a validated Intel-HEX image. These are
  genuine and tested (via a mock transport), but they are **not yet wired into
  `of design`/`of debug` commands** — doing so (and widening the measurement
  surface) is a well-scoped contribution (see [`ROADMAP.md`](ROADMAP.md)).
- **Scoped & staged.** The model acts only through the same `eesh`/engine API you
  do; the verify loop borrows your circuit immutably and only ever drives a
  clone, so nothing touches your circuit until you `apply` (vs `reject`).
- ⚠ Not yet wired: the `wasm32` `fetch` transport (a documented TODO stub); the
  Design/Debug library primitives surfaced as `of` subcommands; auto-flashing a
  generated sketch straight into a live emulator (the staged HEX is what the
  co-sim bridge consumes — a thin follow-up).
- Full design in [`AI.md`](AI.md).

## 8. Learning & content

- Built-in **example projects** and runnable scripts ([`../examples/`](../examples/README.md)).
- The offline assistant's **value calculators** and canned explanations over the
  local parts index.
- ⚠ Not yet wired: graded challenges with automatic grading, and contextual
  glossary/datasheet hover snippets.

## 9. Interop & files

- Native project format (human-readable, diff-friendly, round-trips byte-for-byte).
- **SPICE netlist** import/export, including real `D`/`Q`/`M` device lines,
  `.model` cards, the four controlled sources, and a small vendor-model catalog
  (1N4148 / 2N3904 / 2N2222 / 1N4007 / 2N7000).
- **KiCad** netlist import.
- **Fritzing**-style export and **BOM** (CSV) export.
- Waveform export: **CSV** and **VCD** (view in GTKWave etc.).

## 10. Platform & performance

- Runs on Linux/macOS/Windows terminals and over SSH; CI is green on all three.
- The compute core is I/O-free and **`wasm32`-clean** (`std`, no OS/filesystem/
  network/clock) — the same engine runs in the TUI, headless, and the browser.
- **WASM** browser build: editor, example gallery + tune slider, drag-and-drop
  canvas, shareable links, and real-time co-edit (op-based CRDT merge + a
  WebSocket relay).
- **Determinism**: fixed-seed Monte-Carlo and golden-file reproducibility —
  the same project + seed reproduces bit-for-bit, which is what lets the AI
  verify its own suggestions.
- `criterion` benches gate the hot paths (matrix stamp/solve, event queue,
  co-sim step).
- ⚠ Not yet wired: a full-SBC Raspberry Pi bridge (QEMU-hosted image ↔ simulated
  GPIO) — out of scope for the native emulator by design.
