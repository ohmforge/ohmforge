# ohmforge-mcu — AVR firmware co-simulation (+ experimental ARM/Xtensa cores)

Microcontroller cores for [ohmforge](https://github.com/ohmforge/ohmforge),
their peripherals, and the **co-simulation bridge** that maps MCU pins onto
circuit nodes so firmware runs against a simulated circuit. Cores execute whole
instructions and track cycle counts, so the lockstep loop in the `of` binary can
advance an MCU and the analog/digital engines together in simulated time.

The mature core is **AVR (ATmega328P)**: a working core with GPIO, timers/PWM,
ADC, USART and TWI peripherals plus the co-sim bridge — enough to run
hand-assembled or Intel-HEX AVR programs against a simulated circuit and watch
the pins move. That is what this crate does well.

## Scope, honestly

- **AVR** (ATmega328P / Arduino Uno + Nano, ATmega2560, ATtiny) — the complete
  core. It runs a raw-binary or Intel-HEX image; it does **not** yet implement
  `MUL` or `LPM`/`SPM`, so a stock Arduino sketch that needs them (most do, via
  avr-libc) will not run. There is **no ELF loader**.
- **Cortex-M** (RP2040 / Raspberry Pi Pico, STM32-class) — an **early
  instruction subset** with sparse peripherals; it cannot hold a real Pico or
  STM32 firmware image.
- **Xtensa** (ESP32) — an **early, partial** core (a small instruction subset);
  it cannot execute a real ESP32 binary.

An opcode outside a core's implemented subset **halts the core visibly** and
records the offending opcode (query `halted()` / `fault_opcode()`), rather than
silently continuing — so firmware the core can't fully run is diagnosed, never
silently mis-executed.

The cores are **pure computation** — no wall-clock, no randomness, no I/O — so a
run is deterministic and the crate builds for `wasm32-unknown-unknown`. The core
knows nothing about the analog engine: it reads input voltages and writes pin
drives through a `PinIo`, and the co-sim loop reconciles those with the circuit
graph.

## Usage

```rust
use ohmforge_mcu::avr::board::Uno;

// A reset Arduino Uno (ATmega328P) clocked at 16 MHz.
let mut uno = Uno::new();

// Load firmware — raw binary or Intel HEX — then run it.
let firmware: &[u8] = include_bytes!("blink.hex");
uno.load_firmware(firmware).expect("valid image");

// Advance the core to 100 ms of simulated time, executing whole instructions.
uno.step_to(0.100);

// Read Arduino digital pin 13 (the on-board LED, PB5).
let led_on = uno.digital_read(13);
println!("D13 = {}", if led_on { "HIGH" } else { "LOW" });
```

For co-simulation, exchange pin state each step with `uno.pin_io()` and
`uno.step_with_io(&mut io)`, mapping pins to circuit nodes via
`Uno::digital_pin_id(..)` / `Uno::analog_pin_id(..)`.

---

Part of [**ohmforge**](https://github.com/ohmforge/ohmforge) — a deterministic,
offline circuit & firmware workbench in Rust.

License: **Apache-2.0**.
