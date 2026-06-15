use std::fmt;

#[derive(Debug, PartialEq)]
pub enum Token {
    Illegal(String),
    EOF,

    // Identifiers + literals
    Ident(String),
    Int(String),
    String(String),

    // Operators
    Assign,
    Plus,
    Minus,
    Bang,
    Asterisk,
    Slash,

    Lt,
    Gt,
    Eq,
    NotEq,

    // Delimiters
    Comma,
    Semicolon,

    LParen,
    RParen,
    LBrace,
    RBrace,

    // Keywords
    Function,
    Let,
    True,
    False,
    If,
    Else,
    Return,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Illegal(s) => write!(f, "ILLEGAL({})", s),
            Token::EOF => write!(f, "EOF"),

            Token::Ident(s) => write!(f, "IDENT({})", s),
            Token::Int(s) => write!(f, "INT({})", s),
            Token::String(s) => write!(f, "STRING({})", s),

            // Operators (names instead of symbols)
            Token::Assign => write!(f, "ASSIGN"),
            Token::Plus => write!(f, "PLUS"),
            Token::Minus => write!(f, "MINUS"),
            Token::Bang => write!(f, "BANG"),
            Token::Asterisk => write!(f, "ASTERISK"),
            Token::Slash => write!(f, "SLASH"),

            Token::Lt => write!(f, "LT"),
            Token::Gt => write!(f, "GT"),
            Token::Eq => write!(f, "EQ"),
            Token::NotEq => write!(f, "NOT_EQ"),

            // Delimiters
            Token::Comma => write!(f, "COMMA"),
            Token::Semicolon => write!(f, "SEMICOLON"),

            Token::LParen => write!(f, "LPAREN"),
            Token::RParen => write!(f, "RPAREN"),
            Token::LBrace => write!(f, "LBRACE"),
            Token::RBrace => write!(f, "RBRACE"),

            // Keywords
            Token::Function => write!(f, "FUNCTION"),
            Token::Let => write!(f, "LET"),
            Token::True => write!(f, "TRUE"),
            Token::False => write!(f, "FALSE"),
            Token::If => write!(f, "IF"),
            Token::Else => write!(f, "ELSE"),
            Token::Return => write!(f, "RETURN"),
        }
    }
}
