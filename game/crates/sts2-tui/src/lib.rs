//! Terminal UI for the Slay the Spire 2 simulator.
//!
//! - [`model`] turns the simulator state and its legal actions into a [`model::Screen`];
//! - [`ui`] holds the focus/popup state and maps keys to at most one legal `Action`;
//! - [`render`] draws a frame as a pure function of `(&Sim, &UiState)`;
//! - [`fmt`], [`loc`] and [`text`] localize and format game text.

pub mod app;
pub mod detail;
pub mod fmt;
pub mod loc;
pub mod model;
pub mod render;
pub mod text;
pub mod ui;
