# Roadmap

ohmforge is a **deterministic, offline, scriptable, single-binary analog +
AVR-firmware workbench with a solver-grounded AI assistant** — built for learning,
reproducible CI, and hobby electronics. It is deliberately **not** trying to beat
LTspice/ngspice on device-model fidelity or Wokwi on four-family firmware; those
are the wrong target. The thing the incumbents don't combine — bit-for-bit
determinism, no cloud or licence, runs over SSH and in the browser, scriptable
`.eesh`, an AI grounded in a real solve — is the wedge, and it's real today.

This roadmap is honest on purpose. It says plainly what is **deep** and what is
**early**, and it frames the gaps as **invitations**: the hard core is done, and
the depth grows through contributors. If you like Rust, numerical methods,
emulation, or EE, the meaty, well-scoped work is listed below. Start with
[`CONTRIBUTING.md`](../CONTRIBUTING.md).

---

## Where we are (v0.9.1)

### Deep — the genuine strength

The **analog simulation core** is the real engineering, and it is done well:

- **Modified Nodal Analysis + Newton–Raphson**, the true SPICE architecture — each
  nonlinear device re-linearized every iteration, dual node-voltage/branch-current
  convergence with NaN/inf rejection.
- **Convergence continuation** that actually works: plain Newton first, then
  **gmin stepping**, then **source stepping**, so stiff biases a cold start can't
  crack still solve.
- A reusable **fill-reducing sparse LU** (minimum-degree ordering + reusable
  symbolic factorization) that the engine switches to above a size threshold,
  bit-for-bit identical to the dense path.
- A full **analysis matrix** on top of it: DC operating point, DC/parametric
  sweep, AC, noise, transient (adaptive + fixed step), Monte-Carlo, transfer
  function/pole-zero, and 2-port S-parameters — plus transformers and
  transmission lines.
- End-to-end **determinism**: no wall-clock, no ambient randomness; the same
  project + seed reproduces bit-for-bit in CI, on an ARM SBC, and in the browser.

**AVR (ATmega328P) firmware co-simulation** is the other genuinely usable piece:
a solid AVR instruction subset driving the same analog graph through the `PinIo`
bridge, with GPIO / timers / Fast-PWM / ADC / USART-TX modelled, deterministic and
wall-clock-free.

### Early / experimental — be clear-eyed about these

- **Device-model fidelity.** The models are textbook-level: level-1 MOSFET (body
  tied to source), Ebers–Moll BJT, **no device capacitances**, no Early effect,
  resistor-thermal noise only. So the engine is excellent for linear networks, DC
  bias, and teaching, but **AC/transient/noise off a transistor is not yet
  trustworthy** (no capacitances ⇒ no Miller, no fT).
- **No external validation yet.** Every "golden" test checks the code against the
  same equation it implements; nothing has been differentially tested against
  ngspice/simavr. Treat model-fidelity numbers as self-consistent, not verified.
- **MCU beyond AVR.** The ARM Cortex-M (RP2040, STM32-class) and Xtensa (ESP32)
  cores are experimental/partial — broad decode but peripheral-starved (ARM) or a
  small subset on the wrong ABI (Xtensa). They run hand-assembled test programs,
  not stock firmware. There is **no ELF loader**. AVR implements the multiply
  family and `LPM`, but `SPM`/`SLEEP`/`WDR` are unmodelled and a stock
  avr-libc/Arduino sketch hasn't been verified end-to-end yet.
- **The live AI loop.** Offline (the design-rule linter + value calculators +
  parts index) is solid and always on. Live `of ask` is early grounded Q&A over a
  real DC solve with a narrow measurement surface; the Design/Debug/Firmware
  **verify loop is a real primitive** (tested via a mock transport) but is **not
  yet wired into first-class `of` commands**.
- **Interop.** Fritzing is **export-only**; KiCad is **import-only**.

---

## How to help (the gaps, as contribution areas)

The gaps above map directly onto well-scoped work. These are the areas where a
contributor can make a real, visible difference without having to out-engineer an
incumbent alone.

| Area | Concrete work | Rough difficulty |
|---|---|---|
| **Analog models → real AC/transient** | Add junction + diffusion **capacitances** (diode → BJT → MOSFET); then Early voltage (VAF) and MOSFET body effect. This is the single biggest fidelity unlock — it turns AC/transient on transistors from "not trustworthy" into real. | medium–hard |
| **Correctness harness** | An **ngspice differential-test harness** + a growing reference-circuit corpus, so model work can be *proven* correct instead of hand-reviewed. The biggest credibility unlock. | medium |
| **Device noise** | **Shot** (2qI) and **flicker** (1/f) generators for diode/BJT/MOSFET, on top of the existing resistor-thermal noise. | medium |
| **AVR → real sketches** | Multiply family + `LPM` are done; remaining: a **compiled avr-gcc/Arduino blink regression fixture** (via the opt-in toolchain harness), then `SPM`/`SLEEP`/`WDR` as real sketches demand them. This turns "AVR co-sim" from near-true into fully true — the credible nucleus. | medium |
| **ARM Cortex-M** | A correct RP2040 **XIP/boot2 memory map** and SysTick/UART/SPI peripherals, so a real Pico image can run; more AVR variants. | hard |
| **Wire up the AI** | Surface the existing **verify loop** as real `of design` / `of debug` commands, and **widen the Measurement surface** beyond a couple of DC quantities. | easy–medium |
| **Instruments / UI** | New panels, decoders, polish. | easy–medium |
| **Docs / examples** | Tutorials, more `missing_docs` coverage, worked reference circuits. | good first issue |

**Deferred — only if a contributor champions it:** IC-grade device models (BSIM),
windowed-Xtensa / ESP-IDF-grade ESP32, dual-core RP2040, large vendor model
libraries, and a full-SBC Raspberry Pi bridge (QEMU-hosted image ↔ simulated
GPIO). These are deliberately out of the core scope.

---

## Honest caveats

- **Self-certified correctness.** Until the ngspice differential harness exists,
  all model-fidelity claims are self-consistency, not external verification — and
  we say so rather than imply otherwise.
- **Scope discipline.** The rule is to advertise a capability when it is real in
  the code, not when it is planned. This roadmap, not an aspirational feature
  list, is the current picture; the per-track and milestone notes under
  [`plan/`](plan/) are early historical planning, not a live status board.
- **Determinism is load-bearing.** It's what lets you teach from a result, gate a
  sim in CI, and have the AI re-run and check itself — so it is protected by
  golden-file tests across Linux/macOS/Windows + `aarch64` + WASM.
