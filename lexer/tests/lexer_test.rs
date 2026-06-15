#[cfg(test)]
mod tests {
    use lexer::Lexer;
    use lexer::Token;

    // Helper: collect all tokens until EOF
    fn tokenize(input: &str) -> Vec<Token> {
        let mut lexer = Lexer::new(input);
        let mut tokens = Vec::new();
        loop {
            let tok = lexer.next_token();
            let is_eof = tok == Token::EOF;
            tokens.push(tok);
            if is_eof {
                break;
            }
        }
        tokens
    }

    // -------------------------------------------------------------------------
    // Single-character operators and delimiters
    // -------------------------------------------------------------------------

    #[test]
    fn test_single_char_operators() {
        let input = "+-*/<!>;,(){}=";
        let tokens = tokenize(input);
        assert_eq!(
            tokens,
            vec![
                Token::Plus,
                Token::Minus,
                Token::Asterisk,
                Token::Slash,
                Token::Lt,
                Token::Bang,
                Token::Gt,
                Token::Semicolon,
                Token::Comma,
                Token::LParen,
                Token::RParen,
                Token::LBrace,
                Token::RBrace,
                Token::Assign,
                Token::EOF,
            ]
        );
    }

    // -------------------------------------------------------------------------
    // Two-character operators
    // -------------------------------------------------------------------------

    #[test]
    fn test_eq_operator() {
        let tokens = tokenize("==");
        assert_eq!(tokens, vec![Token::Eq, Token::EOF]);
    }

    #[test]
    fn test_not_eq_operator() {
        let tokens = tokenize("!=");
        assert_eq!(tokens, vec![Token::NotEq, Token::EOF]);
    }

    #[test]
    fn test_assign_not_eq() {
        // Single '=' should be Assign, not Eq
        let tokens = tokenize("=");
        assert_eq!(tokens, vec![Token::Assign, Token::EOF]);
    }

    #[test]
    fn test_bang_not_noteq() {
        // Single '!' should be Bang, not NotEq
        let tokens = tokenize("!");
        assert_eq!(tokens, vec![Token::Bang, Token::EOF]);
    }

    #[test]
    fn test_eq_then_assign() {
        // "== =" should give Eq, Assign
        let tokens = tokenize("== =");
        assert_eq!(tokens, vec![Token::Eq, Token::Assign, Token::EOF]);
    }

    // -------------------------------------------------------------------------
    // Keywords
    // -------------------------------------------------------------------------

    #[test]
    fn test_keywords() {
        let input = "fn let true false if else return";
        let tokens = tokenize(input);
        assert_eq!(
            tokens,
            vec![
                Token::Function,
                Token::Let,
                Token::True,
                Token::False,
                Token::If,
                Token::Else,
                Token::Return,
                Token::EOF,
            ]
        );
    }

    #[test]
    fn test_keyword_not_prefix_of_ident() {
        // "lets" and "functions" are identifiers, not keywords
        let tokens = tokenize("lets functions");
        assert_eq!(
            tokens,
            vec![
                Token::Ident("lets".to_string()),
                Token::Ident("functions".to_string()),
                Token::EOF,
            ]
        );
    }

    // -------------------------------------------------------------------------
    // Identifiers
    // -------------------------------------------------------------------------

    #[test]
    fn test_simple_identifier() {
        let tokens = tokenize("foo");
        assert_eq!(tokens, vec![Token::Ident("foo".to_string()), Token::EOF]);
    }

    #[test]
    fn test_identifier_with_underscore() {
        let tokens = tokenize("_foo _bar baz_qux");
        assert_eq!(
            tokens,
            vec![
                Token::Ident("_foo".to_string()),
                Token::Ident("_bar".to_string()),
                Token::Ident("baz_qux".to_string()),
                Token::EOF,
            ]
        );
    }

    #[test]
    fn test_identifier_leading_underscore_only() {
        let tokens = tokenize("_");
        assert_eq!(tokens, vec![Token::Ident("_".to_string()), Token::EOF]);
    }

    // -------------------------------------------------------------------------
    // Integer literals
    // -------------------------------------------------------------------------

    #[test]
    fn test_single_digit() {
        let tokens = tokenize("0");
        assert_eq!(tokens, vec![Token::Int("0".to_string()), Token::EOF]);
    }

    #[test]
    fn test_multi_digit_integer() {
        let tokens = tokenize("12345");
        assert_eq!(tokens, vec![Token::Int("12345".to_string()), Token::EOF]);
    }

    #[test]
    fn test_multiple_integers() {
        let tokens = tokenize("1 2 3");
        assert_eq!(
            tokens,
            vec![
                Token::Int("1".to_string()),
                Token::Int("2".to_string()),
                Token::Int("3".to_string()),
                Token::EOF,
            ]
        );
    }

    // -------------------------------------------------------------------------
    // String literals
    // -------------------------------------------------------------------------

    #[test]
    fn test_empty_string() {
        let tokens = tokenize(r#""""#);
        assert_eq!(tokens, vec![Token::String("".to_string()), Token::EOF]);
    }

    #[test]
    fn test_simple_string() {
        let tokens = tokenize(r#""hello""#);
        assert_eq!(tokens, vec![Token::String("hello".to_string()), Token::EOF]);
    }

    #[test]
    fn test_string_with_spaces() {
        let tokens = tokenize(r#""hello world""#);
        assert_eq!(
            tokens,
            vec![Token::String("hello world".to_string()), Token::EOF]
        );
    }

    #[test]
    fn test_string_with_escape_sequence() {
        // Backslash causes the next char to be skipped; both chars are included
        // in the raw slice but escape resolution is left to the parser
        let tokens = tokenize(r#""hello \"world\"""#);
        assert_eq!(
            tokens,
            vec![Token::String(r#"hello \"world\""#.to_string()), Token::EOF]
        );
    }

    #[test]
    fn test_unterminated_string() {
        let tokens = tokenize(r#""unterminated"#);
        assert_eq!(
            tokens,
            vec![
                Token::Illegal("unterminated string".to_string()),
                Token::EOF
            ]
        );
    }

    // -------------------------------------------------------------------------
    // Whitespace handling
    // -------------------------------------------------------------------------

    #[test]
    fn test_whitespace_is_skipped() {
        let tokens = tokenize("  \t\n  +  \n  -  ");
        assert_eq!(tokens, vec![Token::Plus, Token::Minus, Token::EOF]);
    }

    #[test]
    fn test_empty_input() {
        let tokens = tokenize("");
        assert_eq!(tokens, vec![Token::EOF]);
    }

    #[test]
    fn test_only_whitespace() {
        let tokens = tokenize("   \n\t  ");
        assert_eq!(tokens, vec![Token::EOF]);
    }

    // -------------------------------------------------------------------------
    // Illegal / unknown characters
    // -------------------------------------------------------------------------

    #[test]
    fn test_illegal_character() {
        let tokens = tokenize("@");
        assert_eq!(tokens[0], Token::Illegal("@".to_string()));
    }

    #[test]
    fn test_illegal_does_not_halt_lexer() {
        let tokens = tokenize("@ + $");
        assert_eq!(
            tokens,
            vec![
                Token::Illegal("@".to_string()),
                Token::Plus,
                Token::Illegal("$".to_string()),
                Token::EOF,
            ]
        );
    }

    // -------------------------------------------------------------------------
    // Full programs
    // -------------------------------------------------------------------------

    #[test]
    fn test_let_statement() {
        let input = "let x = 5;";
        let tokens = tokenize(input);
        assert_eq!(
            tokens,
            vec![
                Token::Let,
                Token::Ident("x".to_string()),
                Token::Assign,
                Token::Int("5".to_string()),
                Token::Semicolon,
                Token::EOF,
            ]
        );
    }

    #[test]
    fn test_function_declaration() {
        let input = "fn add(a, b) { return a + b; }";
        let tokens = tokenize(input);
        assert_eq!(
            tokens,
            vec![
                Token::Function,
                Token::Ident("add".to_string()),
                Token::LParen,
                Token::Ident("a".to_string()),
                Token::Comma,
                Token::Ident("b".to_string()),
                Token::RParen,
                Token::LBrace,
                Token::Return,
                Token::Ident("a".to_string()),
                Token::Plus,
                Token::Ident("b".to_string()),
                Token::Semicolon,
                Token::RBrace,
                Token::EOF,
            ]
        );
    }

    #[test]
    fn test_if_else() {
        let input = "if (x == y) { true } else { false }";
        let tokens = tokenize(input);
        assert_eq!(
            tokens,
            vec![
                Token::If,
                Token::LParen,
                Token::Ident("x".to_string()),
                Token::Eq,
                Token::Ident("y".to_string()),
                Token::RParen,
                Token::LBrace,
                Token::True,
                Token::RBrace,
                Token::Else,
                Token::LBrace,
                Token::False,
                Token::RBrace,
                Token::EOF,
            ]
        );
    }

    #[test]
    fn test_comparison_operators() {
        let input = "a < b; a > b; a == b; a != b;";
        let tokens = tokenize(input);
        assert_eq!(
            tokens,
            vec![
                Token::Ident("a".to_string()),
                Token::Lt,
                Token::Ident("b".to_string()),
                Token::Semicolon,
                Token::Ident("a".to_string()),
                Token::Gt,
                Token::Ident("b".to_string()),
                Token::Semicolon,
                Token::Ident("a".to_string()),
                Token::Eq,
                Token::Ident("b".to_string()),
                Token::Semicolon,
                Token::Ident("a".to_string()),
                Token::NotEq,
                Token::Ident("b".to_string()),
                Token::Semicolon,
                Token::EOF,
            ]
        );
    }

    #[test]
    fn test_arithmetic_expression() {
        let input = "5 * 3 - 2 / 1";
        let tokens = tokenize(input);
        assert_eq!(
            tokens,
            vec![
                Token::Int("5".to_string()),
                Token::Asterisk,
                Token::Int("3".to_string()),
                Token::Minus,
                Token::Int("2".to_string()),
                Token::Slash,
                Token::Int("1".to_string()),
                Token::EOF,
            ]
        );
    }

    #[test]
    fn test_string_in_let_statement() {
        let input = r#"let s = "monkey";"#;
        let tokens = tokenize(input);
        assert_eq!(
            tokens,
            vec![
                Token::Let,
                Token::Ident("s".to_string()),
                Token::Assign,
                Token::String("monkey".to_string()),
                Token::Semicolon,
                Token::EOF,
            ]
        );
    }

    #[test]
    fn test_nested_braces_and_parens() {
        let input = "fn f() { if (true) { 1 } }";
        let tokens = tokenize(input);
        assert_eq!(
            tokens,
            vec![
                Token::Function,
                Token::Ident("f".to_string()),
                Token::LParen,
                Token::RParen,
                Token::LBrace,
                Token::If,
                Token::LParen,
                Token::True,
                Token::RParen,
                Token::LBrace,
                Token::Int("1".to_string()),
                Token::RBrace,
                Token::RBrace,
                Token::EOF,
            ]
        );
    }

    #[test]
    fn test_not_expression() {
        let input = "!true; !false;";
        let tokens = tokenize(input);
        assert_eq!(
            tokens,
            vec![
                Token::Bang,
                Token::True,
                Token::Semicolon,
                Token::Bang,
                Token::False,
                Token::Semicolon,
                Token::EOF,
            ]
        );
    }

    #[test]
    fn test_negation_expression() {
        let input = "-5";
        let tokens = tokenize(input);
        assert_eq!(
            tokens,
            vec![Token::Minus, Token::Int("5".to_string()), Token::EOF]
        );
    }
}
