# Audit tasks — agent-actionable backlog

Items from the 2026-12-25 pre-launch audit, written so a contributor (human
or agent) can pick one up cold. Each item states why it matters, where to
work, and acceptance criteria. Delete an item when it lands; don't let this
file go stale.

Already closed by the audit-fix branch: README Arduino/AI claims now match
the implemented scope, and the AVR multiply family + `LPM` are implemented
with decode/execute tests (`crates/ohmforge-mcu/src/avr/{decode,core}.rs`).

## 1. Compiled avr-gcc / Arduino blink regression fixture

**Why:** multiply + `LPM` removed the known decode blockers, but no stock
compiled sketch has been verified end-to-end. This is the difference between
"AVR co-sim" being near-true and true.

**Where:** `crates/ohmforge-mcu/tests/` — there is already an opt-in external
toolchain harness (`src/toolchain.rs`, `tests/toolchain.rs`,
`external_toolchain_compile_is_opt_in`).

**Acceptance:**
- [ ] A minimal avr-gcc blink (toggle PB5 in a loop, `-mmcu=atmega328p`)
      compiles to Intel HEX in the opt-in test and toggles the pin in co-sim
      without halting (`Avr::halted()` stays false).
- [ ] If the sketch halts, the faulting opcode is reported in the test
      failure and filed as its own item here (likely `SPM`/`SLEEP`/`WDR`).
- [ ] README/docs Arduino wording is updated to match whatever is proven —
      no stronger.

## 2. ngspice differential table (5 circuits)

**Why:** no external-oracle validation exists; every golden test checks the
code against the equation it implements. First question from r/electronics
will be "how do you know it's right?"

**Where:** new `docs/validation/ngspice.md` (or a section in
`docs/guide/simulation.md`); netlists under `examples/validation/`.

**Acceptance:**
- [ ] Five circuits compared against ngspice with stated tolerances:
      resistive divider (DC), RC low-pass (transient + AC corner), diode
      I–V point, BJT common-emitter bias, one AC sweep magnitude/phase.
- [ ] Table shows ohmforge value, ngspice value, relative error, and the
      exact commands/netlists to reproduce both sides.
- [ ] Known model limits (textbook device models, no capacitances) stated
      next to the numbers, not buried.

## 3. Prebuilt release binaries

**Why:** install is `cargo install` only; the stated audience (educators,
makers) often has no Rust toolchain, and cold-build time contradicts any
"try it in 30 seconds" framing.

**Where:** `.github/workflows/` release workflow; README install section.

**Acceptance:**
- [ ] Tagged releases attach `of`/`eesh` binaries for Linux x86_64, macOS
      arm64 + x86_64, Windows x86_64 (or a documented subset with rationale).
- [ ] README leads with browser demo → prebuilt binary → `cargo install`.
- [ ] Checksums published alongside artifacts.

## 4. README demo GIF / browser-demo-first

**Why:** the TUI/braille scope is the most demoable asset and is invisible
above the README fold.

**Where:** `README.md`, `assets/`.

**Acceptance:**
- [ ] A short GIF/screenshot of `of demo` or the TUI above the fold,
      generated from the real binary (script the capture; keep it < ~2 MB).
- [ ] "Try it" leads with the browser demo link before clone-and-build.

## 5. GitHub repository description (repo setting, not code)

**Why:** the description still says "AI-native circuit & firmware
workbench", contradicting the honest repositioning: the live AI is early,
the offline linter is the solid part.

**Acceptance:**
- [ ] Maintainer updates the description to lead with the deterministic
      wedge, e.g. "Deterministic, offline SPICE-class analog + AVR co-sim
      workbench in one Rust binary — terminal or browser."
- [ ] Topics checked against the same positioning.

## 6. Good-first-issues (file 5–8, labeled)

**Why:** CONTRIBUTING describes good-first areas, but launch traffic needs
filed, labeled, self-contained issues to land on.

**Candidates:** one offline-linter rule each; one runnable example each
(RC high-pass, diode clipper, 555 astable); a docs tutorial gap; a
`missing_docs` module; an ngspice corpus circuit (item 2); a device-model
capacitance starter (item 7, scoped to diode junction capacitance only).

**Acceptance:**
- [ ] 5–8 issues filed with `good first issue` label, each with file
      pointers and a test command that proves done.

## 7. Device-model capacitances (diode → BJT → MOSFET)

**Why:** capacitance-free textbook models make transistor AC/transient/noise
not quantitatively trustworthy; this is the biggest fidelity unlock.

**Where:** `crates/ohmforge-core/src/graph.rs` device params,
`crates/ohmforge-sim` device stamps; see `docs/ROADMAP.md`.

**Acceptance (staged; each stage independently mergeable):**
- [ ] Diode junction capacitance (`CJO`/`VJ`/`M`) with transient + AC tests
      against analytic values.
- [ ] BJT junction + diffusion capacitance; Early voltage (`VAF`).
- [ ] MOSFET gate capacitances; body effect.
- [ ] README "textbook-level" caveat narrowed to match what landed, and
      item 2's table extended to a transistor AC case.

## 8. Remaining AVR gaps as sketches demand them

**Why:** `SPM`, `SLEEP`, `WDR`, `BREAK`, `EIJMP`/`EICALL` still decode to
`Instr::Unknown` and halt (`crates/ohmforge-mcu/src/avr/decode.rs`).

**Acceptance:**
- [ ] Each implemented only with decode + execute tests (flags/cycles per
      datasheet), following the multiply/`LPM` pattern in this branch.
- [ ] `SPM` additionally needs a boot-section/self-programming decision
      documented before implementation — do not half-model it.
