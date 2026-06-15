use crate::tokens::Token;

pub struct Lexer<'a> {
    input: &'a str,
    position: usize,      // current char position
    read_position: usize, // next char position
    ch: Option<char>,     // current char
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut l = Self {
            input,
            position: 0,
            read_position: 0,
            ch: None,
        };
        l.read_char();
        l
    }

    pub fn next_token(&mut self) -> Token {
        self.eat_whitespace();

        match self.ch {
            Some('=') => {
                if self.peek_char() == Some('=') {
                    self.read_char();
                    self.read_char();
                    Token::Eq
                } else {
                    self.read_char();
                    Token::Assign
                }
            }

            Some('+') => {
                self.read_char();
                Token::Plus
            }
            Some('-') => {
                self.read_char();
                Token::Minus
            }
            Some('!') => {
                if self.peek_char() == Some('=') {
                    self.read_char();
                    self.read_char();
                    Token::NotEq
                } else {
                    self.read_char();
                    Token::Bang
                }
            }

            Some('*') => {
                self.read_char();
                Token::Asterisk
            }
            Some('/') => {
                self.read_char();
                Token::Slash
            }

            Some('<') => {
                self.read_char();
                Token::Lt
            }
            Some('>') => {
                self.read_char();
                Token::Gt
            }

            Some(';') => {
                self.read_char();
                Token::Semicolon
            }
            Some(',') => {
                self.read_char();
                Token::Comma
            }

            Some('(') => {
                self.read_char();
                Token::LParen
            }
            Some(')') => {
                self.read_char();
                Token::RParen
            }
            Some('{') => {
                self.read_char();
                Token::LBrace
            }
            Some('}') => {
                self.read_char();
                Token::RBrace
            }
            Some('"') => {
                let string = self.read_string();
                match string {
                    Some(s) => Token::String(s.to_string()),
                    None => Token::Illegal("unterminated string".to_string()),
                }
            }

            Some(c) if c.is_alphabetic() || c == '_' => {
                let ident = self.read_identifier();
                return lookup_ident(ident);
            }

            Some(c) if c.is_ascii_digit() => {
                let num = self.read_number();
                Token::Int(num.to_string())
            }

            None => Token::EOF,

            _ => {
                let illegal = &self.input[self.position..self.read_position];
                self.read_char();
                Token::Illegal(illegal.to_string())
            }
        }
    }

    fn read_identifier(&mut self) -> &str {
        let start = self.position;

        while matches!(self.ch, Some(c) if c.is_alphabetic() || c == '_') {
            self.read_char();
        }

        &self.input[start..self.position]
    }

    fn read_number(&mut self) -> &str {
        let start = self.position;

        while matches!(self.ch, Some(c) if c.is_ascii_digit()) {
            self.read_char();
        }

        &self.input[start..self.position]
    }

    fn read_string(&mut self) -> Option<&str> {
        let start = self.read_position;
        self.read_char();

        while let Some(c) = self.ch {
            if c == '"' {
                let s = &self.input[start..self.position];
                self.read_char();
                return Some(s);
            }

            if c == '\\' {
                self.read_char();
            }

            self.read_char();
        }

        None
    }

    fn read_char(&mut self) {
        if let Some(ch) = self.input[self.read_position..].chars().next() {
            self.ch = Some(ch);
            self.position = self.read_position;
            self.read_position += ch.len_utf8();
        } else {
            self.ch = None;
            self.position = self.read_position;
        }
    }

    fn peek_char(&mut self) -> Option<char> {
        self.input[self.read_position..].chars().next()
    }

    fn eat_whitespace(&mut self) {
        while matches!(self.ch, Some(ch) if ch.is_whitespace()) {
            self.read_char();
        }
    }
}

fn lookup_ident(ident: &str) -> Token {
    match ident {
        "fn" => Token::Function,
        "let" => Token::Let,
        "true" => Token::True,
        "false" => Token::False,
        "if" => Token::If,
        "else" => Token::Else,
        "return" => Token::Return,
        _ => Token::Ident(ident.to_string()),
    }
}
