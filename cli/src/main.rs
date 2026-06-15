use std::io;

use lexer::{Lexer, Token};

fn main() {
    loop {
        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        let mut lex = Lexer::new(&input);

        let mut token = lex.next_token();
        loop {
            if token == Token::EOF {
                break;
            }
            println!("{}", token);
            token = lex.next_token();
        }
    }
}
