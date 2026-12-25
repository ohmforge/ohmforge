//! # ohmforge-mcu
//!
//! **AVR (ATmega328P) firmware co-simulation**, plus experimental/partial ARM
//! Cortex-M and Xtensa cores — microcontroller cores, their peripherals, and the
//! **co-simulation bridge** that maps MCU pins onto circuit nodes so firmware
//! runs against a simulated circuit. See `docs/ARCHITECTURE.md` §
//! "Board & MCU emulation."
//!
//! The AVR core is the mature one: a working ATmega328P with GPIO, timers/PWM,
//! ADC, USART and TWI peripherals, and the co-sim bridge that drives a circuit
//! from pin state. That — the AVR core, its peripherals, and the bridge — is what
//! this crate does well.
//!
//! Cores (see `docs/ROADMAP.md` for what is next):
//! - `avr`     — ATmega328P (Arduino Uno/Nano), ATmega2560, ATtiny. The most
//!   complete core. It executes a hand-assembled or Intel-HEX program; it does
//!   **not** yet implement `MUL` or `LPM`/`SPM`, so a stock Arduino sketch that
//!   needs them (most do, via avr-libc) will not run — it halts on the first such
//!   opcode (see below). There is **no ELF loader**.
//! - `cortexm` — RP2040 (Raspberry Pi Pico) and STM32-class (Cortex-M0+/M3/M4):
//!   an **early instruction subset** with sparse peripherals. It cannot hold a
//!   real Pico or STM32 firmware image.
//! - `xtensa`  — ESP32 (Xtensa LX6): an **early, partial** core (a small
//!   instruction subset); it cannot execute a real ESP32 binary.
//!
//! A RISC-V core (RV32I for ESP32-C-class) is not yet implemented.
//!
//! # Unsupported opcodes halt visibly
//!
//! An opcode outside a core's implemented subset decodes to `Instr::Unknown` and,
//! when executed, **halts the core and records the offending opcode** rather than
//! silently doing nothing. A host or co-sim loop reads this via the core's
//! `halted()` / `fault_opcode()` methods (consistent across the AVR and Cortex-M
//! cores). This is deliberate: a silent no-op would let firmware the core cannot
//! fully run produce wrong results with no error — the worst failure mode for a
//! tool whose value is trust.
//!
//! The cores are **pure computation** — no wall-clock, no randomness, no I/O —
//! so a run is deterministic and the crate builds for `wasm32-unknown-unknown`.
//! Firmware drives the [`McuCore`] trait; the co-simulation bridge maps its pins
//! onto circuit nodes through a [`PinIo`] exchange.

pub mod avr;
pub mod boundary;
pub mod cortexm;
pub mod pin;
pub mod xtensa;

/// External-toolchain compile orchestration (`.ino`/`.c` → HEX → emulator).
///
/// Opt-in behind the `toolchain` cargo feature and excluded on `wasm32`, so the
/// default build and tests need no external compiler. See the module docs.
#[cfg(all(feature = "toolchain", not(target_arch = "wasm32")))]
pub mod toolchain;

pub use boundary::{InputThresholds, OutputDrive, Thevenin};
pub use pin::{PinDrive, PinId, PinIo};

mod sealed {
    /// Seals [`McuCore`]: the set of supported cores is first-party, so
    /// downstream crates cannot implement it. (Unsealing later is a
    /// non-breaking change, should an external-core story ever be added.)
    pub trait Sealed {}
}

/// A microcontroller core the emulator can run.
///
/// The core executes whole instructions ("instruction-accurate"): cycle counts
/// are tracked so [`step_to`](McuCore::step_to) can map simulated time onto the
/// instruction stream, but sub-instruction timing is not yet modelled.
///
/// # Co-simulation
///
/// Beyond standalone stepping, the trait carries the **bridge surface** the
/// lockstep co-sim loop (in the `of` binary) needs: [`next_event`](McuCore::next_event)
/// tells the loop when the core next wants to run, [`step_to_cycle`](McuCore::step_to_cycle)
/// advances it to a cycle bound while exchanging pin state through a [`PinIo`],
/// and [`pin_count`](McuCore::pin_count) sizes that exchange. The core itself
/// knows nothing about the analog engine — it only reads input voltages and
/// writes pin drives; the loop reconciles those with the circuit graph.
#[allow(private_bounds)] // intentional sealed-trait pattern (see `sealed::Sealed`)
pub trait McuCore: sealed::Sealed {
    /// Execute exactly one instruction (or service one pending interrupt),
    /// advancing the program counter and the core's cycle counter.
    fn step(&mut self);

    /// Advance execution until the core's elapsed time reaches (at most) `t`
    /// seconds, executing whole instructions. Because stepping is
    /// instruction-accurate, the core may stop a fraction of an instruction past
    /// `t`.
    fn step_to(&mut self, t: f64);

    /// Load firmware from an image already in memory. Raw binary images are
    /// copied into flash verbatim (little-endian 16-bit words); an image that
    /// begins with `:` is parsed as Intel HEX. ELF is not yet supported.
    fn load_firmware(&mut self, image: &[u8]) -> Result<(), FirmwareError>;

    /// The number of pins in this core's [`PinIo`] exchange, so the co-sim loop
    /// can size one with [`PinIo::new`].
    fn pin_count(&self) -> usize;

    /// The absolute cycle count at which the core next has something scheduled
    /// that the loop should not step past — a timer compare/overflow (and so a
    /// possible PWM edge or interrupt), a USART bit boundary, or an ADC
    /// conversion completing — or `None` if nothing is pending and the core would
    /// simply free-run.
    ///
    /// The loop takes `t_next = min(core.next_event(), sim.next_event(), …)` and
    /// advances both engines to it, so an early (but never late) wake only costs
    /// a little efficiency, never correctness.
    fn next_event(&self) -> Option<u64>;

    /// Co-simulation step: sample `io`'s input voltages (feeding the ADC and the
    /// digital-input thresholds), execute whole instructions until the elapsed
    /// cycle count reaches at least `until_cycle`, then publish the resulting pin
    /// drives back into `io`. Returns the cycle count actually reached.
    ///
    /// Inputs are sampled once at entry: within a lockstep interval the circuit's
    /// node voltages are held constant, so this matches the loop's contract.
    /// Calling with `until_cycle <= cycles` runs no instructions but still
    /// performs the exchange.
    fn step_to_cycle(&mut self, until_cycle: u64, io: &mut PinIo) -> u64;
}

/// Why a firmware image could not be loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FirmwareError {
    /// The image format is recognised but not yet supported (e.g. ELF).
    UnsupportedFormat,
    /// The image is malformed or does not fit the target's flash.
    BadImage,
}

impl core::fmt::Display for FirmwareError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            FirmwareError::UnsupportedFormat => f.write_str(
                "unsupported firmware format (only raw binary and Intel HEX are supported)",
            ),
            FirmwareError::BadImage => {
                f.write_str("malformed firmware image, or it does not fit the target flash")
            }
        }
    }
}

impl std::error::Error for FirmwareError {}
