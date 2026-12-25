# ohmforge-sim — MNA / Newton-Raphson analog engine

The simulation heart of [ohmforge](https://github.com/ohmforge/ohmforge). It
assembles a Modified Nodal Analysis system from an `ohmforge_core::Circuit`,
solves it, and returns typed `Signal`s. Alongside `ohmforge-core` it is the
**dependency-free, `wasm32`-clean, deterministic** compute core — it takes no
clock, no filesystem, and no unseeded randomness, so every run reproduces
bit-for-bit on a given build (across runs and thread counts); across platforms,
linear results match bit-for-bit and transcendental ones to a tight tolerance.

It is a genuine SPICE-architecture engine: a Modified Nodal Analysis formulation
with a Newton-Raphson solver (gmin and source-stepping convergence aids) feeding
a reusable fill-reducing sparse LU. Analyses include DC operating point,
time-domain transient, small-signal AC (Bode), DC and parametric sweeps, noise
and seeded Monte-Carlo tolerance analysis, transformers (coupled inductors),
transmission lines, and a pole-zero / transfer-function path. An optional
`parallel` feature (native only, no extra deps) runs independent analyses across
OS threads.

The device models are **textbook**: level-1 MOSFET, Ebers-Moll BJT, Shockley
diode, and controlled sources — all **capacitance-free** (no junction/Miller
capacitance, no Early effect). That makes the engine excellent for linear
networks, DC bias, and teaching, and its results on linear networks are sound.
But **AC, transient, and noise results on transistors are not yet trustworthy**
for real analog design; growing device-model depth (junction/diffusion
capacitances, Early effect, device noise) is a priority contribution area. The
models are also self-certified — not yet differentially validated against
ngspice — so treat fidelity numbers as unverified.

## Usage

```rust
use ohmforge_core::graph::{Circuit, NetId, PartKind};
use ohmforge_core::value::Value;
use ohmforge_core::units::Unit;
use ohmforge_sim::{Engine, Analysis};

// 5 V across a 10k / 10k divider.
let mut c = Circuit::new("divider");
let vin = c.new_net();
let mid = c.new_net();
c.add_part("V1", PartKind::VoltageSource, Value::parse("5", Unit::Volt).ok(), vec![vin, NetId::GROUND]);
c.add_part("R1", PartKind::Resistor, Value::parse("10k", Unit::Ohm).ok(), vec![vin, mid]);
c.add_part("R2", PartKind::Resistor, Value::parse("10k", Unit::Ohm).ok(), vec![mid, NetId::GROUND]);

// Solve the DC operating point: one Signal per node.
let signals = Engine::new()
    .run(&c, &Analysis::OperatingPoint)
    .expect("circuit solves");

for s in &signals {
    println!("{} = {:?} {:?}", s.name, s.y, s.unit);
}
```

Other analyses are just other `Analysis` variants, e.g.
`Analysis::Transient { duration: 1e-3, step: None }` or
`Analysis::Ac { f_start: 10.0, f_stop: 1e6, points_per_decade: 20 }`.

---

Part of [**ohmforge**](https://github.com/ohmforge/ohmforge) — a deterministic,
offline circuit & firmware workbench in Rust.

License: **Apache-2.0**.
