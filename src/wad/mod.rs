//! WAD file parser
//!
//! Parses Doom WAD files and populates Records.

pub mod parser;
pub mod map_loader;

pub use parser::*;
pub use map_loader::*;
