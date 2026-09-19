mod lexing;
mod parser;

use lexing::Token;
use logos::Logos;
use parser::Parser;

fn main() {
    let source = "just_int_preem x = 20;";

    let lexer = Token::lexer(source);

    let tokens: Vec<Token> = lexer.map(|token| token.unwrap()).collect();

    println!("TOKENS:");
    println!("{tokens:?}");

    let mut parser = Parser::new(tokens);

    let ast = parser.parse();

    println!("AST:");
    println!("{ast:#?}");
}
