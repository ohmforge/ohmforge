//! # ohmforge-tui
//!
//! The terminal UI (`ratatui` + `crossterm`): schematic rendering with a live
//! voltage/current overlay, high-resolution **braille** waveform plots, dockable
//! panels (schematic, scope, shell, AI chat, parts palette, instruments), a
//! command palette, and mouse-driven part placement. Works over SSH.
//!
//! Rendering is decoupled from simulation via snapshots, so a slow redraw never
//! stalls the solver. See docs/ARCHITECTURE.md § "The TUI." (Roadmap M0+.)

pub mod app;
pub mod breadboard;
pub mod canvas;
pub mod current;
pub mod overlay;
pub mod playback;
pub mod plot;
#[cfg(feature = "terminal")]
pub mod run;
pub mod schematic;
pub mod screen;

pub use app::{
    App, AppEvent, Backend, EditAction, KeyCode, KeyEvent, MouseEvent, MouseKind, PanelId,
};
pub use breadboard::Breadboard;
pub use canvas::{Canvas, CanvasEvent, Cell, PartKind as CanvasPartKind, Placement};
pub use current::{branch_currents, flow_glyph, BranchCurrent, BranchCurrents};
pub use overlay::{NodeVoltages, Overlay};
pub use playback::Playback;
pub use plot::Plot;
#[cfg(feature = "terminal")]
pub use run::run;
pub use schematic::Schematic;
pub use screen::{Pane, Screen};
