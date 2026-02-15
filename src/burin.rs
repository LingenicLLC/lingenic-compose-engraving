//! Burin definitions in .engraving format.

use chisel_path::Burin;
#[cfg(test)]
use chisel_path::BurinProfile;

/// Burin definition (named burin in font).
#[derive(Debug, Clone)]
pub struct BurinDef {
    /// Burin name.
    pub name: String,
    /// Burin tool.
    pub burin: Burin,
}

impl BurinDef {
    /// Create a lozenge (diamond) burin definition.
    pub fn lozenge(name: &str, angle: i32, face_width: i64) -> Self {
        Self {
            name: name.to_string(),
            burin: Burin::lozenge(angle).face_width(face_width),
        }
    }

    /// Create a square burin definition.
    pub fn square(name: &str, face_width: i64) -> Self {
        Self {
            name: name.to_string(),
            burin: Burin::square().face_width(face_width),
        }
    }

    /// Create a round burin definition.
    pub fn round(name: &str, face_width: i64) -> Self {
        Self {
            name: name.to_string(),
            burin: Burin::round().face_width(face_width),
        }
    }

    /// Create a flat burin definition.
    pub fn flat(name: &str, face_width: i64) -> Self {
        Self {
            name: name.to_string(),
            burin: Burin::flat().face_width(face_width),
        }
    }

    /// Create a spitsticker burin definition.
    pub fn spitsticker(name: &str) -> Self {
        Self {
            name: name.to_string(),
            burin: Burin::spitsticker(),
        }
    }

    /// Get the underlying burin.
    pub fn burin(&self) -> &Burin {
        &self.burin
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lozenge_burin() {
        let burin = BurinDef::lozenge("fine", 45, 10 * 100);
        assert_eq!(burin.name, "fine");
        assert!(matches!(burin.burin.profile, BurinProfile::Lozenge { angle: 45 }));
    }

    #[test]
    fn test_round_burin() {
        let burin = BurinDef::round("stipple", 5 * 100);
        assert_eq!(burin.name, "stipple");
        assert!(matches!(burin.burin.profile, BurinProfile::Round));
    }
}
