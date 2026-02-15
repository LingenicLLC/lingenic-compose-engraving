//! Engrave path representation.

use pen_path::{Point, Connector};

/// A point in an engrave path with pressure.
#[derive(Debug, Clone, Copy)]
pub struct EngravePoint {
    pub x: i64,
    pub y: i64,
    /// Pressure at this point (0-100, affects line width).
    pub pressure: Option<i32>,
}

impl EngravePoint {
    pub fn new(x: i64, y: i64) -> Self {
        Self {
            x,
            y,
            pressure: None,
        }
    }

    pub fn with_pressure(mut self, pressure: i32) -> Self {
        self.pressure = Some(pressure.clamp(0, 100));
        self
    }

    pub fn to_point(&self) -> Point {
        Point::new(self.x, self.y)
    }
}

/// A segment in an engrave path.
#[derive(Debug, Clone, Copy)]
pub struct EngraveSegment {
    pub point: EngravePoint,
    pub connector: Option<Connector>,
}

/// An engrave path: sequence of points with pressures.
#[derive(Debug, Clone, Default)]
pub struct EngravePath {
    pub segments: Vec<EngraveSegment>,
    pub closed: bool,
}

impl EngravePath {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a point with connector.
    pub fn push(&mut self, point: EngravePoint, connector: Option<Connector>) {
        self.segments.push(EngraveSegment { point, connector });
    }

    /// Add a point connected by line.
    pub fn line_to(&mut self, x: i64, y: i64) {
        if let Some(last) = self.segments.last_mut() {
            last.connector = Some(Connector::Line);
        }
        self.segments.push(EngraveSegment {
            point: EngravePoint::new(x, y),
            connector: None,
        });
    }

    /// Add a point connected by curve.
    pub fn curve_to(&mut self, x: i64, y: i64) {
        if let Some(last) = self.segments.last_mut() {
            last.connector = Some(Connector::Curve);
        }
        self.segments.push(EngraveSegment {
            point: EngravePoint::new(x, y),
            connector: None,
        });
    }

    /// Close the path.
    pub fn close(&mut self) {
        self.closed = true;
    }

    /// Check if path is empty.
    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }

    /// Number of points.
    pub fn len(&self) -> usize {
        self.segments.len()
    }

    /// Get pressures at each point.
    pub fn pressures(&self) -> Vec<Option<i32>> {
        self.segments.iter().map(|s| s.point.pressure).collect()
    }

    /// Check if this path uses explicit pressures.
    pub fn has_explicit_pressures(&self) -> bool {
        self.segments.iter().any(|s| s.point.pressure.is_some())
    }

    /// Get the default pressure (from first point or fallback).
    pub fn default_pressure(&self) -> i32 {
        self.segments
            .first()
            .and_then(|s| s.point.pressure)
            .unwrap_or(50)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engrave_path() {
        let mut path = EngravePath::new();
        path.push(EngravePoint::new(0, 0).with_pressure(30), Some(Connector::Line));
        path.push(EngravePoint::new(0, 700).with_pressure(80), None);

        assert_eq!(path.len(), 2);
        assert!(!path.closed);
        assert!(path.has_explicit_pressures());
    }

    #[test]
    fn test_pressures() {
        let mut path = EngravePath::new();
        path.push(EngravePoint::new(0, 0).with_pressure(20), Some(Connector::Line));
        path.push(EngravePoint::new(100, 0).with_pressure(80), None);

        let pressures = path.pressures();
        assert_eq!(pressures[0], Some(20));
        assert_eq!(pressures[1], Some(80));
    }
}
