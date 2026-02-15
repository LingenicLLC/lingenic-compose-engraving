//! Rendering engraved glyphs from .engraving fonts.
//!
//! Engraved lines are rendered with swelling widths based on pressure,
//! creating the characteristic look of copperplate engraving.

use chisel_path::BurinProfile;
use pen_path::{ColorRgb, Cp};
use crate::font::Font;
use crate::glyph::Glyph;
use crate::path::EngravePath;

/// Options for rendering engraved glyphs.
#[derive(Debug, Clone)]
pub struct RenderOptions {
    /// Ink color (for print rendering).
    pub ink_color: ColorRgb,
    /// Paper/plate color.
    pub paper_color: ColorRgb,
    /// Whether to show burr effect (drypoint).
    pub show_burr: bool,
    /// Show stroke outlines (debug mode).
    pub show_outlines: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            ink_color: ColorRgb::rgb(20, 20, 25),      // Near-black ink
            paper_color: ColorRgb::rgb(252, 250, 245), // Warm paper
            show_burr: false,
            show_outlines: false,
        }
    }
}

impl RenderOptions {
    /// Classic copperplate look.
    pub fn copperplate() -> Self {
        Self::default()
    }

    /// Drypoint look with burr.
    pub fn drypoint() -> Self {
        Self {
            show_burr: true,
            ..Self::default()
        }
    }

    /// Set the ink color.
    pub fn with_ink_color(mut self, color: ColorRgb) -> Self {
        self.ink_color = color;
        self
    }
}

/// Rendered stroke envelope (variable-width path).
#[derive(Debug, Clone)]
pub struct StrokeEnvelope {
    /// Left edge points.
    pub left: Vec<(Cp, Cp)>,
    /// Right edge points.
    pub right: Vec<(Cp, Cp)>,
    /// Whether path is closed.
    pub closed: bool,
}

/// Render an engrave path into a stroke envelope.
fn render_engrave_path(
    path: &EngravePath,
    burin_width: Cp,
    _profile: &BurinProfile,
    _options: &RenderOptions,
) -> StrokeEnvelope {
    let mut left = Vec::new();
    let mut right = Vec::new();

    for (i, seg) in path.segments.iter().enumerate() {
        let x = seg.point.x;
        let y = seg.point.y;
        let pressure = seg.point.pressure.unwrap_or(path.default_pressure());

        // Calculate perpendicular to path direction
        let (dx, dy) = if i + 1 < path.segments.len() {
            let next = &path.segments[i + 1];
            let d_x = (next.point.x - x) as f64;
            let d_y = (next.point.y - y) as f64;
            let len = (d_x * d_x + d_y * d_y).sqrt().max(1.0);
            (-d_y / len, d_x / len)
        } else if i > 0 {
            let prev = &path.segments[i - 1];
            let d_x = (x - prev.point.x) as f64;
            let d_y = (y - prev.point.y) as f64;
            let len = (d_x * d_x + d_y * d_y).sqrt().max(1.0);
            (-d_y / len, d_x / len)
        } else {
            (0.0, 1.0)
        };

        // Width varies with pressure
        let width_factor = pressure as f64 / 100.0;
        let half_width = (burin_width as f64 * width_factor / 2.0) as Cp;

        // Offset for left and right edges
        let left_x = x + (dx * half_width as f64) as Cp;
        let left_y = y + (dy * half_width as f64) as Cp;
        let right_x = x - (dx * half_width as f64) as Cp;
        let right_y = y - (dy * half_width as f64) as Cp;

        left.push((left_x, left_y));
        right.push((right_x, right_y));
    }

    StrokeEnvelope {
        left,
        right,
        closed: path.closed,
    }
}

/// Render a glyph to SVG.
pub fn render_glyph_to_svg(
    font: &Font,
    glyph: &Glyph,
    options: &RenderOptions,
) -> String {
    let mut paths = String::new();

    for stroke in &glyph.strokes {
        let burin = font.get_burin(&stroke.burin_name)
            .map(|b| b.burin.clone())
            .unwrap_or_else(|| chisel_path::Burin::lozenge(45));

        let envelope = render_engrave_path(
            &stroke.path,
            burin.face_width,
            &burin.profile,
            options,
        );

        // Build closed path from left edge + reversed right edge
        if !envelope.left.is_empty() {
            let mut path_d = String::new();

            // Start with left edge
            let first = envelope.left[0];
            path_d.push_str(&format!("M{},{}", first.0, first.1));

            for (x, y) in envelope.left.iter().skip(1) {
                path_d.push_str(&format!(" L{},{}", x, y));
            }

            // Continue with reversed right edge
            for (x, y) in envelope.right.iter().rev() {
                path_d.push_str(&format!(" L{},{}", x, y));
            }

            path_d.push_str(" Z");

            // Draw filled stroke
            paths.push_str(&format!(
                r#"<path d="{}" fill="rgb({},{},{})" />"#,
                path_d,
                options.ink_color.r, options.ink_color.g, options.ink_color.b
            ));
            paths.push('\n');

            // Add burr effect if requested
            if options.show_burr && stroke.leave_burr {
                paths.push_str(&format!(
                    r##"<path d="{}" fill="none" stroke="rgb({},{},{})" stroke-width="2" stroke-opacity="0.3" filter="url(#blur)" />"##,
                    path_d,
                    options.ink_color.r, options.ink_color.g, options.ink_color.b
                ));
                paths.push('\n');
            }
        }
    }

    // Calculate viewBox
    let width = glyph.advance_width.max(100);
    let height = font.metrics.ascender - font.metrics.descender;
    let min_y = font.metrics.descender;

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 {} {} {}" width="{}" height="{}">
<defs>
  <filter id="blur"><feGaussianBlur stdDeviation="1" /></filter>
</defs>
<rect width="100%" height="100%" fill="rgb({},{},{})" />
{}
</svg>"##,
        min_y, width, height, width, height,
        options.paper_color.r, options.paper_color.g, options.paper_color.b,
        paths
    )
}

/// Render a glyph to SVG path data only (for embedding).
pub fn render_glyph_paths(
    font: &Font,
    glyph: &Glyph,
    options: &RenderOptions,
) -> Vec<String> {
    let mut result = Vec::new();

    for stroke in &glyph.strokes {
        let burin = font.get_burin(&stroke.burin_name)
            .map(|b| b.burin.clone())
            .unwrap_or_else(|| chisel_path::Burin::lozenge(45));

        let envelope = render_engrave_path(
            &stroke.path,
            burin.face_width,
            &burin.profile,
            options,
        );

        if !envelope.left.is_empty() {
            let mut path_d = String::new();
            let first = envelope.left[0];
            path_d.push_str(&format!("M{},{}", first.0, first.1));

            for (x, y) in envelope.left.iter().skip(1) {
                path_d.push_str(&format!(" L{},{}", x, y));
            }

            for (x, y) in envelope.right.iter().rev() {
                path_d.push_str(&format!(" L{},{}", x, y));
            }

            path_d.push_str(" Z");
            result.push(path_d);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;

    #[test]
    fn test_render_glyph() {
        let source = r#"
.font-begin Test
  units-per-em 1000
  ascender 800
  descender -200

  .burin-begin main
    profile Lozenge
    angle 45
    face-width 20
  .burin-end

  .glyph-begin l U+006C
    advance-width 250
    engrave main 125,100◊30 ⏤ 125,700◊30
  .glyph-end

.font-end
"#;

        let font = parse(source).unwrap();
        let glyph = font.get_glyph(0x006C).unwrap();

        let svg = render_glyph_to_svg(&font, glyph, &RenderOptions::default());
        assert!(svg.contains("<svg"));
        assert!(svg.contains("<path"));
    }

    #[test]
    fn test_render_options() {
        let options = RenderOptions::drypoint();
        assert!(options.show_burr);

        let options = RenderOptions::copperplate();
        assert!(!options.show_burr);
    }
}
