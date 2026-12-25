# The AI assistant (`ohmforge-ai`)

The assistant's job is to make EE *approachable* without being a black box. Its
guiding rule: **the AI works through the same API you do, and verifies its claims
by running the simulator.** No hand-waving — numbers come from a real solve, and
you always see and approve any change.

Be clear about what is shipped vs. early. The **offline** surface (a design-rule
linter + value calculators + a parts index) is solid and always reachable with no
key. The **live** `of ask` path is early grounded Q&A over a real DC solve. The
**Design / Debug / Firmware** modes below are **real library primitives** — the
verify loop is genuine and tested — but they are **not yet wired into first-class
`of` commands**; think of this document as describing the mechanism and the
direction, with the maturity of each piece called out.

## Capabilities

| Mode | Maturity | Prompt shape | Output |
|---|---|---|---|
| **Offline linter / calculators** | **shipped, no key** | `of review` / `of drc`; "what series R for a 20 mA LED?" | Deterministic design-rule review/DRC, value calculators, and canned explanations over the local parts index. Always available offline. |
| **Ask** | **live, early** | "why is Q1 saturated?" | Explanation grounded in a real operating-point solve (real node voltages, not guesses). Measurement surface is still narrow. |
| **Design** | **library primitive** (not yet an `of` command) | "5V→3.3V, 500 mA, low ripple" | A netlist patch (parts + wiring + values) scratch-applied to a clone, re-simulated, and checked against a spec before it's presented; you apply/reject. |
| **Debug** | **library primitive** | "the LED won't light" | Reads sim output, localizes the single most-likely faulty part from a real re-solve, proposes a fix, re-simulates to confirm. |
| **Firmware** | **library primitive** | "fade the LED with PWM on the Uno" | An Arduino-style sketch emitted as a validated **Intel HEX** image, staged for the co-sim bridge (`ohmforge-mcu`'s `load_firmware`); flashing it into a live emulator is a follow-up. |

## How it works — tool-using and verified

The model is given **tools** that map onto the same `ohmforge-core`/`ohmforge-sim` API the shell uses. It doesn't emit prose that a human must transcribe; it *acts*, observes results, and iterates.

```
add_part(type, ref, value, nodes)      run_transient(duration)
wire(a, b)                             run_op() / run_ac(...) / sweep(...)
set_param(ref, param, value)           read_signal(sig)  →  numbers
remove(ref)                            measure(fn, sig)  →  value+units
list_parts() / show(ref|node)          board_add(model) / flash(fw)
propose_patch(...)  →  staged, needs   read_regs(board) / read_pins(board)
                       user approval
```

**The verification loop** (what keeps it honest) — a real, tested primitive today,
and the mechanism the Design/Debug modes are built from, even though those modes
aren't yet surfaced as `of` subcommands:

```
1. model proposes a change via propose_patch(...)     # staged, not yet applied
2. ohmforge-ai applies it to a scratch copy of the project
3. ohmforge-sim runs the relevant analysis
4. model reads the real results (read_signal/measure)
5. if the result misses the spec → iterate (back to 1)
   if it meets the spec         → present the diff + the sim evidence
6. user runs `apply` or `reject`
```

So a "design a 3.3V divider/dropper" answer arrives with measured output voltage
and current from an *actual DC solve of the proposed circuit* — not a
plausible-looking schematic that may or may not work. (The spec quantities the
loop measures today are DC node voltages and branch currents; widening that
measurement surface — toward AC/transient figures of merit — is a tracked
contribution area in [`ROADMAP.md`](ROADMAP.md).)

## Guardrails

- **Nothing is applied without approval.** Design/debug output is a **staged patch**; `apply`/`reject` is always the user's call. The TUI shows the diff.
- **Grounded, not guessed.** Explanations cite real measured values from the current run. If the model wants to claim "V(out)=3.28 V," it must have read it.
- **Scoped tools.** The AI can build/simulate/read; it can't touch the filesystem, network, or shell out to toolchains except through explicit, user-visible actions (e.g. `flash`, which the user sees).
- **Transparency.** Every tool call the AI makes is logged in the session transcript and is itself replayable/undoable.

## Provider & model

- Uses the **Claude API** (Messages API with tool use). Default to the latest capable models; pin a config-selectable model id. Keep the tool schema small and typed so calls are cheap and reliable.
- **Streaming** responses into the AI panel; tool calls render as they happen ("added R1… running transient… reading V(out)…").
- **Prompt caching** for the static system prompt + tool schema + parts-index context to cut cost/latency on multi-turn sessions.
- API key via env/config; **never** hard-coded. No telemetry.

## RAG / knowledge

- A local **parts & datasheet index** (device parameters, typical values, pinouts, common circuits) is retrieved and injected as context so the model reasons over *real* part behavior and this project's actual state, not just its training prior.
- The index is versioned and shippable, which also powers **offline mode**.

## Offline mode

This is the most solid part of the AI surface, and it needs no key and no network.
Offline, the assistant is a **design-rule linter + calculators + parts index**
running on **deterministic heuristics + the local index**: value calculators
(Ohm/divider/RC corner/current-limit resistor), rule-based design-rule checks
(floating nodes, no ground reference, source shorted, LED with no series
resistor), and canned explanations for indexed parts/circuits. It degrades
gracefully rather than disappearing.

## Why this design

Tinkerers get burned by confident-but-wrong AI. Binding the assistant to a **deterministic simulator it must consult and re-run** turns "sounds right" into "measured right," and keeps the human in the loop for every change. That's the whole point: friendly *and* trustworthy. The parts that are shipped (offline linting + calculators, grounded Ask) already live by this rule; the verify loop extends it to proposed changes as that surface gets wired into first-class commands.
