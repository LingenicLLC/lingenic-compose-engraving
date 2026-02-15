//! Glyph structure for engraving fonts.

use crate::path::EngravePath;

/// A glyph in an engraved font.
#[derive(Debug, Clone)]
pub struct Glyph {
    /// Glyph name.
    pub name: String,
    /// Unicode codepoint.
    pub codepoint: u32,
    /// Advance width (in font units).
    pub advance_width: i64,
    /// Left side bearing (optional).
    pub lsb: Option<i64>,
    /// Engraved strokes in this glyph.
    pub strokes: Vec<GlyphStroke>,
}

/// An engraved stroke within a glyph.
#[derive(Debug, Clone)]
pub struct GlyphStroke {
    /// Burin name to use.
    pub burin_name: String,
    /// The path to engrave.
    pub path: EngravePath,
    /// Whether to leave burr (drypoint effect).
    pub leave_burr: bool,
    /// Whether stroke ends with a flick.
    pub flick_exit: bool,
}

impl Glyph {
    /// Create a new glyph.
    pub fn new(name: &str, codepoint: u32) -> Self {
        Self {
            name: name.to_string(),
            codepoint,
            advance_width: 0,
            lsb: None,
            strokes: Vec::new(),
        }
    }

    /// Set advance width.
    pub fn with_advance_width(mut self, width: i64) -> Self {
        self.advance_width = width;
        self
    }

    /// Add a stroke.
    pub fn add_stroke(&mut self, stroke: GlyphStroke) {
        self.strokes.push(stroke);
    }

    /// Get character this glyph represents.
    pub fn char(&self) -> Option<char> {
        char::from_u32(self.codepoint)
    }

    /// Check if glyph is empty.
    pub fn is_empty(&self) -> bool {
        self.strokes.is_empty()
    }
}

impl GlyphStroke {
    /// Create a new stroke.
    pub fn new(burin_name: &str, path: EngravePath) -> Self {
        Self {
            burin_name: burin_name.to_string(),
            path,
            leave_burr: false,
            flick_exit: false,
        }
    }

    /// Set burr (drypoint effect).
    pub fn with_burr(mut self) -> Self {
        self.leave_burr = true;
        self
    }

    /// Set flick exit.
    pub fn with_flick(mut self) -> Self {
        self.flick_exit = true;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_glyph_creation() {
        let glyph = Glyph::new("A", 0x0041)
            .with_advance_width(600);

        assert_eq!(glyph.name, "A");
        assert_eq!(glyph.codepoint, 0x0041);
        assert_eq!(glyph.advance_width, 600);
        assert_eq!(glyph.char(), Some('A'));
    }
}
