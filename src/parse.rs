//! Parser for .engraving format.

use crate::font::Font;
use crate::glyph::{Glyph, GlyphStroke};
use crate::burin::BurinDef;
use crate::plate::PlateDef;
use crate::path::{EngravePath, EngravePoint};
use crate::token::{Token, Tokenizer};
use chisel_path::Material;

/// Parse error.
#[derive(Debug, Clone)]
pub struct ParseError {
    pub message: String,
    pub line: usize,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Parse error at line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ParseError {}

/// Parser state.
struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    line: usize,
}

impl Parser {
    fn new(source: &str) -> Self {
        Self {
            tokens: Tokenizer::tokenize(source),
            pos: 0,
            line: 1,
        }
    }

    fn current(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::Eof)
    }

    fn advance(&mut self) -> &Token {
        let tok = self.current().clone();
        if tok == Token::Newline {
            self.line += 1;
        }
        self.pos += 1;
        self.tokens.get(self.pos - 1).unwrap_or(&Token::Eof)
    }

    fn skip_newlines(&mut self) {
        while matches!(self.current(), Token::Newline | Token::Comment(_)) {
            self.advance();
        }
    }

    fn expect_command(&mut self, name: &str) -> Result<(), ParseError> {
        self.skip_newlines();
        match self.current() {
            Token::Command(cmd) if cmd == name => {
                self.advance();
                Ok(())
            }
            other => Err(ParseError {
                message: format!("Expected .{}, got {:?}", name, other),
                line: self.line,
            }),
        }
    }

    fn expect_ident(&mut self) -> Result<String, ParseError> {
        match self.current().clone() {
            Token::Ident(s) => {
                self.advance();
                Ok(s)
            }
            other => Err(ParseError {
                message: format!("Expected identifier, got {:?}", other),
                line: self.line,
            }),
        }
    }

    fn expect_integer(&mut self) -> Result<i64, ParseError> {
        match self.current().clone() {
            Token::Integer(n) => {
                self.advance();
                Ok(n)
            }
            other => Err(ParseError {
                message: format!("Expected integer, got {:?}", other),
                line: self.line,
            }),
        }
    }

    fn expect_codepoint(&mut self) -> Result<u32, ParseError> {
        match self.current().clone() {
            Token::Codepoint(cp) => {
                self.advance();
                Ok(cp)
            }
            other => Err(ParseError {
                message: format!("Expected codepoint (U+XXXX), got {:?}", other),
                line: self.line,
            }),
        }
    }

    fn parse_font(&mut self) -> Result<Font, ParseError> {
        self.expect_command("font-begin")?;
        let name = self.expect_ident()?;
        let mut font = Font::new(&name);

        loop {
            self.skip_newlines();
            match self.current().clone() {
                Token::Command(cmd) => match cmd.as_str() {
                    "font-end" => {
                        self.advance();
                        break;
                    }
                    "burin-begin" => {
                        let burin = self.parse_burin()?;
                        let name = burin.name.clone();
                        font.add_burin(&name, burin);
                    }
                    "plate-begin" => {
                        let plate = self.parse_plate()?;
                        let name = plate.name.clone();
                        font.add_plate(&name, plate);
                    }
                    "glyph-begin" => {
                        let glyph = self.parse_glyph()?;
                        font.add_glyph(glyph);
                    }
                    "kerning-begin" => {
                        self.parse_kerning(&mut font)?;
                    }
                    other => {
                        return Err(ParseError {
                            message: format!("Unknown command in font: .{}", other),
                            line: self.line,
                        });
                    }
                },
                Token::Ident(key) => {
                    self.advance();
                    let value = self.expect_integer()?;
                    match key.as_str() {
                        "units-per-em" => font.metrics.units_per_em = value,
                        "ascender" => font.metrics.ascender = value,
                        "descender" => font.metrics.descender = value,
                        "cap-height" => font.metrics.cap_height = Some(value),
                        "x-height" => font.metrics.x_height = Some(value),
                        "default-pressure" => font.metrics.default_pressure = Some(value as i32),
                        _ => {}
                    }
                }
                Token::Eof => {
                    return Err(ParseError {
                        message: "Unexpected end of file in font".to_string(),
                        line: self.line,
                    });
                }
                _ => {
                    self.advance();
                }
            }
        }

        Ok(font)
    }

    fn parse_burin(&mut self) -> Result<BurinDef, ParseError> {
        self.advance(); // skip .burin-begin
        let name = self.expect_ident()?;
        let mut profile = String::from("Lozenge");
        let mut angle: i32 = 45;
        let mut face_width: i64 = 10 * 100;

        loop {
            self.skip_newlines();
            match self.current().clone() {
                Token::Command(cmd) if cmd == "burin-end" => {
                    self.advance();
                    break;
                }
                Token::Ident(key) => {
                    self.advance();
                    match key.as_str() {
                        "profile" => profile = self.expect_ident()?,
                        "angle" => angle = self.expect_integer()? as i32,
                        "face-width" => face_width = self.expect_integer()?,
                        _ => {}
                    }
                }
                _ => {
                    self.advance();
                }
            }
        }

        let burin = match profile.as_str() {
            "Lozenge" => BurinDef::lozenge(&name, angle, face_width),
            "Square" => BurinDef::square(&name, face_width),
            "Round" => BurinDef::round(&name, face_width),
            "Flat" => BurinDef::flat(&name, face_width),
            "Spitsticker" => BurinDef::spitsticker(&name),
            _ => BurinDef::lozenge(&name, angle, face_width),
        };

        Ok(burin)
    }

    fn parse_plate(&mut self) -> Result<PlateDef, ParseError> {
        self.advance(); // skip .plate-begin
        let name = self.expect_ident()?;
        let mut material = Material::Copper;
        let mut hardness: Option<i32> = None;

        loop {
            self.skip_newlines();
            match self.current().clone() {
                Token::Command(cmd) if cmd == "plate-end" => {
                    self.advance();
                    break;
                }
                Token::Ident(key) => {
                    self.advance();
                    match key.as_str() {
                        "material" => {
                            let mat_name = self.expect_ident()?;
                            material = match mat_name.as_str() {
                                "Copper" => Material::Copper,
                                "Steel" => Material::Steel,
                                "Brass" => Material::Brass,
                                "Zinc" => Material::Zinc,
                                "Silver" => Material::Silver,
                                "Gold" => Material::Gold,
                                "WoodEndGrain" | "Boxwood" => Material::WoodEndGrain,
                                _ => Material::Copper,
                            };
                        }
                        "hardness" => hardness = Some(self.expect_integer()? as i32),
                        _ => {}
                    }
                }
                _ => {
                    self.advance();
                }
            }
        }

        let mut plate = PlateDef::new(&name, material);
        if let Some(h) = hardness {
            plate = plate.with_hardness(h);
        }

        Ok(plate)
    }

    fn parse_glyph(&mut self) -> Result<Glyph, ParseError> {
        self.advance(); // skip .glyph-begin
        let name = self.expect_ident()?;
        let codepoint = self.expect_codepoint()?;
        let mut glyph = Glyph::new(&name, codepoint);

        loop {
            self.skip_newlines();
            match self.current().clone() {
                Token::Command(cmd) if cmd == "glyph-end" => {
                    self.advance();
                    break;
                }
                Token::Ident(key) => {
                    self.advance();
                    match key.as_str() {
                        "advance-width" => {
                            glyph.advance_width = self.expect_integer()?;
                        }
                        "lsb" => {
                            glyph.lsb = Some(self.expect_integer()?);
                        }
                        "engrave" => {
                            let stroke = self.parse_stroke()?;
                            glyph.add_stroke(stroke);
                        }
                        _ => {}
                    }
                }
                _ => {
                    self.advance();
                }
            }
        }

        Ok(glyph)
    }

    fn parse_stroke(&mut self) -> Result<GlyphStroke, ParseError> {
        let burin_name = self.expect_ident()?;
        let path = self.parse_engrave_path()?;
        let mut stroke = GlyphStroke::new(&burin_name, path);

        // Check for stroke options
        loop {
            match self.current().clone() {
                Token::Ident(key) if key == "burr" => {
                    self.advance();
                    stroke = stroke.with_burr();
                }
                Token::Flick => {
                    self.advance();
                    stroke = stroke.with_flick();
                }
                Token::Newline | Token::Eof | Token::Command(_) => break,
                _ => break,
            }
        }

        Ok(stroke)
    }

    fn parse_engrave_path(&mut self) -> Result<EngravePath, ParseError> {
        let mut path = EngravePath::new();
        let mut _has_flick = false;

        loop {
            match self.current().clone() {
                Token::Point(x, y) => {
                    self.advance();
                    path.push(EngravePoint::new(x, y), None);
                }
                Token::PointPressure(x, y, p) => {
                    self.advance();
                    path.push(EngravePoint::new(x, y).with_pressure(p), None);
                }
                Token::ConnectorTok(conn) => {
                    self.advance();
                    if let Some(last) = path.segments.last_mut() {
                        last.connector = Some(conn);
                    }
                }
                Token::ClosePath => {
                    self.advance();
                    path.closed = true;
                }
                Token::Flick => {
                    self.advance();
                    _has_flick = true;
                    break;
                }
                // Stop at other keywords
                Token::Ident(ref s) if s == "burr" => {
                    break;
                }
                Token::Newline | Token::Eof | Token::Command(_) | Token::Ident(_) => {
                    break;
                }
                _ => {
                    self.advance();
                }
            }
        }

        Ok(path)
    }

    fn parse_kerning(&mut self, font: &mut Font) -> Result<(), ParseError> {
        self.advance(); // skip .kerning-begin

        loop {
            self.skip_newlines();
            match self.current().clone() {
                Token::Command(cmd) if cmd == "kerning-end" => {
                    self.advance();
                    break;
                }
                Token::Ident(key) if key == "pair" => {
                    self.advance();
                    let left = self.expect_ident()?;
                    let right = self.expect_ident()?;
                    let adjustment = self.expect_integer()?;

                    if let (Some(&left_cp), Some(&right_cp)) = (
                        font.glyphs_by_name.get(&left),
                        font.glyphs_by_name.get(&right),
                    ) {
                        font.add_kerning(left_cp, right_cp, adjustment);
                    }
                }
                _ => {
                    self.advance();
                }
            }
        }

        Ok(())
    }
}

/// Parse a .engraving source string into a Font.
pub fn parse(source: &str) -> Result<Font, ParseError> {
    let mut parser = Parser::new(source);
    parser.skip_newlines();
    parser.parse_font()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_font() {
        let source = r#"
.font-begin TestFont
  units-per-em 1000
  ascender 800
  descender -200

  .burin-begin main
    profile Lozenge
    angle 45
  .burin-end

  .glyph-begin l U+006C
    advance-width 250
    engrave main 125,100 ⏤ 125,700
  .glyph-end

.font-end
"#;

        let font = parse(source).unwrap();
        assert_eq!(font.name, "TestFont");
        assert_eq!(font.metrics.units_per_em, 1000);
        assert!(font.get_burin("main").is_some());
        assert!(font.get_glyph(0x006C).is_some());
    }

    #[test]
    fn test_parse_with_pressure() {
        let source = r#"
.font-begin Test
  .burin-begin fine
    profile Lozenge
    angle 45
  .burin-end

  .glyph-begin A U+0041
    advance-width 600
    engrave fine 50,0◊20 ⏤ 300,720◊80 ⏤ 550,0◊20
  .glyph-end
.font-end
"#;

        let font = parse(source).unwrap();
        let glyph = font.get_glyph(0x0041).unwrap();
        assert_eq!(glyph.strokes.len(), 1);
        assert!(glyph.strokes[0].path.has_explicit_pressures());
    }

    #[test]
    fn test_parse_plate() {
        let source = r#"
.font-begin Test
  .plate-begin copper
    material Copper
    hardness 35
  .plate-end
.font-end
"#;

        let font = parse(source).unwrap();
        let plate = font.get_plate("copper").unwrap();
        assert_eq!(plate.name, "copper");
    }
}
