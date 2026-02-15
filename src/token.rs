//! Tokenizer for .engraving format.

use std::str::CharIndices;
use pen_path::Connector;

/// Token types in .engraving format.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    /// `.font-begin`, `.glyph-end`, etc.
    Command(String),
    /// Identifier: font name, burin name, glyph name
    Ident(String),
    /// Unicode codepoint: U+0041
    Codepoint(u32),
    /// Integer number
    Integer(i64),
    /// Floating point number
    Float(f64),
    /// Point coordinates: 400,50
    Point(i64, i64),
    /// Point with pressure: 400,50◊80
    PointPressure(i64, i64, i32),
    /// Connector symbols
    ConnectorTok(Connector),
    /// Close path symbol ↻
    ClosePath,
    /// Flick exit symbol ⤴
    Flick,
    /// Comment (lines starting with #)
    Comment(String),
    /// Newline
    Newline,
    /// End of input
    Eof,
}

/// Tokenizer for .engraving source.
pub struct Tokenizer<'a> {
    source: &'a str,
    chars: CharIndices<'a>,
    current: Option<(usize, char)>,
    line: usize,
    column: usize,
}

impl<'a> Tokenizer<'a> {
    pub fn new(source: &'a str) -> Self {
        let mut chars = source.char_indices();
        let current = chars.next();
        Self {
            source,
            chars,
            current,
            line: 1,
            column: 1,
        }
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.current.map(|(_, c)| c);
        if let Some((_, ch)) = self.current {
            if ch == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
        }
        self.current = self.chars.next();
        c
    }

    fn peek(&self) -> Option<char> {
        self.current.map(|(_, c)| c)
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek() {
            if c == ' ' || c == '\t' {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn read_while<F: Fn(char) -> bool>(&mut self, pred: F) -> String {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if pred(c) {
                s.push(c);
                self.advance();
            } else {
                break;
            }
        }
        s
    }

    fn read_command(&mut self) -> Token {
        self.advance(); // skip '.'
        let name = self.read_while(|c| c.is_alphanumeric() || c == '-' || c == '_');
        Token::Command(name)
    }

    fn read_comment(&mut self) -> Token {
        self.advance(); // skip '#'
        let text = self.read_while(|c| c != '\n');
        Token::Comment(text)
    }

    fn read_codepoint(&mut self) -> Token {
        self.advance(); // skip 'U'
        self.advance(); // skip '+'
        let hex = self.read_while(|c| c.is_ascii_hexdigit());
        let value = u32::from_str_radix(&hex, 16).unwrap_or(0);
        Token::Codepoint(value)
    }

    fn read_number_or_point(&mut self) -> Token {
        let neg = if self.peek() == Some('-') {
            self.advance();
            true
        } else {
            false
        };

        let int_part = self.read_while(|c| c.is_ascii_digit());
        let mut value: i64 = int_part.parse().unwrap_or(0);
        if neg {
            value = -value;
        }

        // Check for comma (point syntax: x,y)
        if self.peek() == Some(',') {
            self.advance(); // skip ','
            let neg_y = if self.peek() == Some('-') {
                self.advance();
                true
            } else {
                false
            };
            let y_part = self.read_while(|c| c.is_ascii_digit());
            let mut y: i64 = y_part.parse().unwrap_or(0);
            if neg_y {
                y = -y;
            }

            // Check for pressure modifier ◊
            if self.peek() == Some('◊') {
                self.advance();
                let p_part = self.read_while(|c| c.is_ascii_digit());
                let p: i32 = p_part.parse().unwrap_or(50);
                return Token::PointPressure(value, y, p);
            }

            return Token::Point(value, y);
        }

        // Check for decimal point (float)
        if self.peek() == Some('.') {
            self.advance();
            let frac_part = self.read_while(|c| c.is_ascii_digit());
            let float_str = format!("{}.{}", int_part, frac_part);
            let mut f: f64 = float_str.parse().unwrap_or(0.0);
            if neg {
                f = -f;
            }
            return Token::Float(f);
        }

        Token::Integer(value)
    }

    fn read_ident(&mut self) -> Token {
        let s = self.read_while(|c| c.is_alphanumeric() || c == '-' || c == '_');

        // Check for U+XXXX codepoint
        if s == "U" && self.peek() == Some('+') {
            self.advance(); // skip '+'
            let hex = self.read_while(|c| c.is_ascii_hexdigit());
            let value = u32::from_str_radix(&hex, 16).unwrap_or(0);
            return Token::Codepoint(value);
        }

        Token::Ident(s)
    }

    /// Read the next token.
    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        let c = match self.peek() {
            Some(c) => c,
            None => return Token::Eof,
        };

        match c {
            '\n' => {
                self.advance();
                Token::Newline
            }
            '.' => self.read_command(),
            '#' => self.read_comment(),
            '⏤' => {
                self.advance();
                Token::ConnectorTok(Connector::Line)
            }
            '⌒' => {
                self.advance();
                Token::ConnectorTok(Connector::Curve)
            }
            '∠' => {
                self.advance();
                Token::ConnectorTok(Connector::Corner)
            }
            '↻' => {
                self.advance();
                Token::ClosePath
            }
            '⤴' => {
                self.advance();
                Token::Flick
            }
            '-' | '0'..='9' => self.read_number_or_point(),
            'U' if self.source[self.current.unwrap().0..].starts_with("U+") => {
                self.read_codepoint()
            }
            c if c.is_alphabetic() => self.read_ident(),
            _ => {
                self.advance();
                self.next_token() // skip unknown char
            }
        }
    }

    /// Tokenize entire source.
    pub fn tokenize(source: &str) -> Vec<Token> {
        let mut tokenizer = Tokenizer::new(source);
        let mut tokens = Vec::new();

        loop {
            let tok = tokenizer.next_token();
            if tok == Token::Eof {
                tokens.push(tok);
                break;
            }
            tokens.push(tok);
        }

        tokens
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command() {
        let tokens = Tokenizer::tokenize(".font-begin");
        assert_eq!(tokens[0], Token::Command("font-begin".to_string()));
    }

    #[test]
    fn test_point() {
        let tokens = Tokenizer::tokenize("400,50");
        assert_eq!(tokens[0], Token::Point(400, 50));
    }

    #[test]
    fn test_point_with_pressure() {
        let tokens = Tokenizer::tokenize("400,50◊80");
        assert_eq!(tokens[0], Token::PointPressure(400, 50, 80));
    }

    #[test]
    fn test_codepoint() {
        let tokens = Tokenizer::tokenize("U+0041");
        assert_eq!(tokens[0], Token::Codepoint(0x0041));
    }

    #[test]
    fn test_connectors() {
        let tokens = Tokenizer::tokenize("⏤ ⌒ ∠ ↻ ⤴");
        assert_eq!(tokens[0], Token::ConnectorTok(Connector::Line));
        assert_eq!(tokens[1], Token::ConnectorTok(Connector::Curve));
        assert_eq!(tokens[2], Token::ConnectorTok(Connector::Corner));
        assert_eq!(tokens[3], Token::ClosePath);
        assert_eq!(tokens[4], Token::Flick);
    }
}
