//! Font structure and metrics for engraving fonts.

use std::collections::HashMap;
use crate::glyph::Glyph;
use crate::burin::BurinDef;
use crate::plate::PlateDef;

/// An engraved font (copperplate, intaglio).
#[derive(Debug, Clone)]
pub struct Font {
    /// Font name.
    pub name: String,
    /// Font metrics.
    pub metrics: FontMetrics,
    /// Named burin definitions.
    pub burins: HashMap<String, BurinDef>,
    /// Plate/material definitions.
    pub plates: HashMap<String, PlateDef>,
    /// Default plate name.
    pub default_plate: Option<String>,
    /// Glyphs indexed by codepoint.
    pub glyphs: HashMap<u32, Glyph>,
    /// Glyphs indexed by name.
    pub glyphs_by_name: HashMap<String, u32>,
    /// Kerning pairs: (left, right) -> adjustment.
    pub kerning: HashMap<(u32, u32), i64>,
}

/// Font metrics.
#[derive(Debug, Clone, Copy, Default)]
pub struct FontMetrics {
    /// Units per em (typically 1000 or 2048).
    pub units_per_em: i64,
    /// Ascender height.
    pub ascender: i64,
    /// Descender depth.
    pub descender: i64,
    /// x-height (height of lowercase letters).
    pub x_height: Option<i64>,
    /// Capital letter height.
    pub cap_height: Option<i64>,
    /// Default pressure (0-100).
    pub default_pressure: Option<i32>,
}

impl Font {
    /// Create a new empty font.
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            metrics: FontMetrics::default(),
            burins: HashMap::new(),
            plates: HashMap::new(),
            default_plate: None,
            glyphs: HashMap::new(),
            glyphs_by_name: HashMap::new(),
            kerning: HashMap::new(),
        }
    }

    /// Add a burin definition.
    pub fn add_burin(&mut self, name: &str, burin: BurinDef) {
        self.burins.insert(name.to_string(), burin);
    }

    /// Get a burin definition by name.
    pub fn get_burin(&self, name: &str) -> Option<&BurinDef> {
        self.burins.get(name)
    }

    /// Add a plate definition.
    pub fn add_plate(&mut self, name: &str, plate: PlateDef) {
        if self.default_plate.is_none() {
            self.default_plate = Some(name.to_string());
        }
        self.plates.insert(name.to_string(), plate);
    }

    /// Get a plate definition by name.
    pub fn get_plate(&self, name: &str) -> Option<&PlateDef> {
        self.plates.get(name)
    }

    /// Add a glyph.
    pub fn add_glyph(&mut self, glyph: Glyph) {
        let codepoint = glyph.codepoint;
        self.glyphs_by_name.insert(glyph.name.clone(), codepoint);
        self.glyphs.insert(codepoint, glyph);
    }

    /// Get a glyph by codepoint.
    pub fn get_glyph(&self, codepoint: u32) -> Option<&Glyph> {
        self.glyphs.get(&codepoint)
    }

    /// Get a glyph by name.
    pub fn get_glyph_by_name(&self, name: &str) -> Option<&Glyph> {
        self.glyphs_by_name.get(name).and_then(|cp| self.glyphs.get(cp))
    }

    /// Get a glyph by character.
    pub fn get_glyph_for_char(&self, c: char) -> Option<&Glyph> {
        self.glyphs.get(&(c as u32))
    }

    /// Add a kerning pair.
    pub fn add_kerning(&mut self, left: u32, right: u32, adjustment: i64) {
        self.kerning.insert((left, right), adjustment);
    }

    /// Get kerning adjustment.
    pub fn get_kerning(&self, left: u32, right: u32) -> i64 {
        self.kerning.get(&(left, right)).copied().unwrap_or(0)
    }

    /// Number of glyphs.
    pub fn glyph_count(&self) -> usize {
        self.glyphs.len()
    }
}

impl FontMetrics {
    /// Create metrics with units per em.
    pub fn new(units_per_em: i64) -> Self {
        Self {
            units_per_em,
            ..Default::default()
        }
    }

    /// Set ascender.
    pub fn with_ascender(mut self, ascender: i64) -> Self {
        self.ascender = ascender;
        self
    }

    /// Set descender.
    pub fn with_descender(mut self, descender: i64) -> Self {
        self.descender = descender;
        self
    }

    /// Set x-height.
    pub fn with_x_height(mut self, x_height: i64) -> Self {
        self.x_height = Some(x_height);
        self
    }

    /// Total line height.
    pub fn line_height(&self) -> i64 {
        self.ascender - self.descender
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_font_creation() {
        let mut font = Font::new("Copperplate");
        font.metrics = FontMetrics::new(1000)
            .with_ascender(800)
            .with_descender(-200);

        assert_eq!(font.name, "Copperplate");
        assert_eq!(font.metrics.units_per_em, 1000);
        assert_eq!(font.metrics.line_height(), 1000);
    }
}
