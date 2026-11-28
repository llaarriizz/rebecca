mod interpreter;
mod lexing;
mod parser;
mod types;

use interpreter::Interpreter;
use lexing::Token;
use logos::Logos;
use parser::Parser;
use std::env;
use std::fs;

fn main() {
    //get the arguments passed to our interpreter
    let args: Vec<String> = env::args().collect();

    //make sure the user gave us a filename
    if args.len() < 2 {
        println!("Usage: cargo run <filename> or nothing will happen choom");
        return;
    }

    let filename = &args[1];

    //read the entire file into a String
    let source = fs::read_to_string(filename).expect("Could not read the file");

    let mut lexer = Token::lexer(&source);

    let mut tokens: Vec<Token> = Vec::new();
    while let Some(token) = lexer.next() {
        match token {
            Ok(token) => tokens.push(token),
            Err(_) => panic!("Couldn't read '{}' choom!", &source[lexer.span()]),
        }
    }

    let mut parser = Parser::new(tokens);

    let ast = parser.parse();
    let mut interpreter = Interpreter::new();
    interpreter.execute(ast);
}
