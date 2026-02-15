//! # ｢‍｣ Lingenic Compose Engraving
//!
//! Parser and renderer for `.engraving` copperplate font files.
//!
//! This crate provides:
//! - `.engraving` format parser
//! - Font, Glyph, Burin, Plate structures
//! - Stroke rendering via `chisel-path`
//!
//! ## Format Overview
//!
//! The `.engraving` format uses a verbose, self-documenting syntax:
//!
//! ```text
//! .font-begin Copperplate
//!   units-per-em 1000
//!   ascender 800
//!
//!   .plate-begin copper
//!     material Copper
//!   .plate-end
//!
//!   .burin-begin fine
//!     profile Lozenge
//!     angle 45
//!     face-width 10
//!   .burin-end
//!
//!   .glyph-begin A U+0041
//!     advance-width 600
//!     engrave fine 50,0 ◊20 ⏤ 300,720 ◊80 ⏤ 550,0 ◊20
//!   .glyph-end
//!
//! .font-end
//! ```
//!
//! ## Pressure Symbol
//!
//! - `◊` (U+25CA) - Pressure at point (affects line width/depth)
//!
//! ## Path Symbols
//!
//! - `⏤` (U+23E4) - Straight line
//! - `⌒` (U+2312) - Smooth curve
//! - `∠` (U+2220) - Corner/angle
//! - `↻` (U+21BB) - Close path
//! - `⤴` (U+2934) - Flick exit (lift-off)
//!
//! ## Example
//!
//! ```
//! use lingenic_compose_engraving::{Font, parse};
//!
//! let source = r#"
//! .font-begin Test
//!   units-per-em 1000
//!
//!   .burin-begin main
//!     profile Lozenge
//!     angle 45
//!   .burin-end
//!
//!   .glyph-begin l U+006C
//!     advance-width 250
//!     engrave main 125,0 ◊30 ⏤ 125,720 ◊30
//!   .glyph-end
//!
//! .font-end
//! "#;
//!
//! let font = parse(source).unwrap();
//! assert_eq!(font.name, "Test");
//! assert_eq!(font.glyphs.len(), 1);
//! ```

pub mod token;
pub mod parse;
pub mod font;
pub mod glyph;
pub mod burin;
pub mod plate;
pub mod path;
pub mod render;

// Re-exports
pub use font::{Font, FontMetrics};
pub use glyph::{Glyph, GlyphStroke};
pub use burin::BurinDef;
pub use plate::PlateDef;
pub use path::EngravePath;
pub use parse::{parse, ParseError};

// Re-export chisel-path and pen-path types
pub use chisel_path::{
    Burin, BurinProfile, Substrate, Material, Grain,
    EngraveDynamics, Burr, LightSource,
};
pub use pen_path::{Point, Cp, ColorRgb, Connector};
