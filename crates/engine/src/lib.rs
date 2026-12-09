//! Widget Workshop's game: the gadgets, the simulation and the editor,
//! drawn into an 8-bit picture in the game's palette. No platform code:
//! the `openwgt` crate shows it in a window and plays its sounds.

pub mod assets;
pub mod doc;
pub mod editor;
pub mod files;
pub mod gadget;
pub mod gadgets;
pub mod gfx;
pub mod lang;
pub mod link;
pub mod net;
pub mod opendata;
pub mod opengfx;
pub mod openparts;
pub mod opensfx;
pub mod plot;
pub mod port_parts;
pub mod puzzle;
pub mod script;
pub mod sim;
pub mod text;

#[cfg(test)]
pub(crate) mod l10n_tests;
