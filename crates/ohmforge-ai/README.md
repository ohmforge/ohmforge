# ohmforge-ai — the AI assistant

The AI assistant for [ohmforge](https://github.com/ohmforge/ohmforge). It is
**offline-first**: a deterministic design-rule linter, value calculators, a
parts index, and an interactive tutor need no key or network. With a model it
adds **grounded Q&A over a real DC solve** (early), working through **tools**
that map onto the same circuit API the shell uses (add parts, wire, set params,
run analyses, read signals). A clone-and-measure **verify primitive**
re-simulates a proposal before it is shown, and nothing is applied to the live
circuit without user approval.

The offline surface needs no API key; a live model is reached only through a
synchronous
`Transport` trait — a `MockTransport` for tests, and an opt-in `HttpTransport`
(behind the `http` feature) for a live round-trip on native. The crate compiles
for the browser with no TLS stack in the default build.

## Usage

Offline DRC — no key, no network:

```rust
use ohmforge_core::graph::{Circuit, NetId, PartKind};
use ohmforge_core::value::Value;
use ohmforge_core::units::Unit;
use ohmforge_ai::{drc_check, Severity};

// A 5 V source directly shorting an LED (no series resistor).
let mut c = Circuit::new("led");
let n = c.new_net();
c.add_part("V1", PartKind::VoltageSource, Value::parse("5", Unit::Volt).ok(), vec![n, NetId::GROUND]);
c.add_part("D1", PartKind::Diode(Default::default()), None, vec![n, NetId::GROUND]);

for f in drc_check(&c) {
    println!("[{}] {}", f.severity.tag(), f.message);
    assert!(matches!(f.severity, Severity::Error | Severity::Warning));
}
```

To enable the live transport, build with `--features http` and supply the API
key through the environment (`api_key_from_env`); it is never committed.

---

Part of [**ohmforge**](https://github.com/ohmforge/ohmforge) — a deterministic,
offline circuit & firmware workbench in Rust.

License: **Apache-2.0**.
