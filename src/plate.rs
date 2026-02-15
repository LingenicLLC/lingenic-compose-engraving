//! Plate/material definitions in .engraving format.

use chisel_path::{Substrate, Material};

/// Plate definition (named material in font).
#[derive(Debug, Clone)]
pub struct PlateDef {
    /// Plate name.
    pub name: String,
    /// Plate substrate.
    pub plate: Substrate,
}

impl PlateDef {
    /// Create a new plate definition.
    pub fn new(name: &str, material: Material) -> Self {
        Self {
            name: name.to_string(),
            plate: Substrate::new(material),
        }
    }

    /// Create a copper plate definition.
    pub fn copper(name: &str) -> Self {
        Self {
            name: name.to_string(),
            plate: Substrate::copper_plate(),
        }
    }

    /// Create a steel plate definition.
    pub fn steel(name: &str) -> Self {
        Self {
            name: name.to_string(),
            plate: Substrate::steel_plate(),
        }
    }

    /// Create a zinc plate definition.
    pub fn zinc(name: &str) -> Self {
        Self {
            name: name.to_string(),
            plate: Substrate::zinc_plate(),
        }
    }

    /// Create a silver plate definition.
    pub fn silver(name: &str) -> Self {
        Self {
            name: name.to_string(),
            plate: Substrate::silver(),
        }
    }

    /// Create a gold plate definition.
    pub fn gold(name: &str) -> Self {
        Self {
            name: name.to_string(),
            plate: Substrate::gold(),
        }
    }

    /// Create an end-grain wood definition (for wood engraving).
    pub fn boxwood(name: &str) -> Self {
        Self {
            name: name.to_string(),
            plate: Substrate::wood_engraving(),
        }
    }

    /// Set hardness.
    pub fn with_hardness(mut self, hardness: i32) -> Self {
        self.plate = self.plate.hardness(hardness);
        self
    }

    /// Get the underlying plate.
    pub fn plate(&self) -> &Substrate {
        &self.plate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_copper_plate() {
        let plate = PlateDef::copper("main");
        assert_eq!(plate.name, "main");
        assert_eq!(plate.plate.material, Material::Copper);
    }

    #[test]
    fn test_steel_plate() {
        let plate = PlateDef::steel("hard");
        assert_eq!(plate.name, "hard");
        assert_eq!(plate.plate.material, Material::Steel);
    }
}
