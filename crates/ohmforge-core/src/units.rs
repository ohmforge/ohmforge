//! Physical units. Every quantity in ohmforge carries one, so results print
//! correctly and dimensionally-wrong wiring can be caught early.

/// The physical dimension of a [`crate::Value`].
///
/// # Stability
/// Not `#[non_exhaustive]`: callers match these units exhaustively. Adding one is
/// a breaking change (minor pre-1.0, or major).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unit {
    /// Electric potential, volts (V).
    Volt,
    /// Current, amperes (A).
    Ampere,
    /// Resistance, ohms (Ω).
    Ohm,
    /// Capacitance, farads (F).
    Farad,
    /// Inductance, henries (H).
    Henry,
    /// Frequency, hertz (Hz).
    Hertz,
    /// Time, seconds (s).
    Second,
    /// Power, watts (W).
    Watt,
    /// Dimensionless (gain, count, ratio).
    None,
}

impl Unit {
    /// The SI symbol used when formatting values.
    pub const fn symbol(self) -> &'static str {
        match self {
            Unit::Volt => "V",
            Unit::Ampere => "A",
            Unit::Ohm => "Ω",
            Unit::Farad => "F",
            Unit::Henry => "H",
            Unit::Hertz => "Hz",
            Unit::Second => "s",
            Unit::Watt => "W",
            Unit::None => "",
        }
    }
}

impl std::fmt::Display for Unit {
    /// The SI symbol (empty for [`Unit::None`]).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.symbol())
    }
}
