use logos::Logos;

#[derive(Logos, Debug, PartialEq, Clone)]
#[logos(skip r"[ \t\n\f]+")] //ignore this regex pattern between tokens
pub enum Token {
    #[token("just_int_preem")]
    Int,

    #[token("just_float_preem")]
    Float,

    #[token("just_bool_preem")]
    Bool,

    #[token("just_string_preem")]
    String,

    //print function
    #[token("boom")]
    Boom,

    #[token("(")]
    LeftParen,

    #[token(")")]
    RightParen,

    #[regex("[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_string())]
    Identifier(String),

    #[regex("[0-9]+", |lex| lex.slice().parse::<i32>().unwrap())]
    Number(i32),

    #[regex(r#""[^"]*""#, |lex| lex.slice()[1..lex.slice().len() - 1].to_string())]
    StringLiteral(String),

    #[token("=")]
    Equals,

    #[token("+")]
    Plus,

    #[token("-")]
    Minus,

    #[token("*")]
    Multiply,

    #[token("/")]
    Divide,

    #[token(";")]
    Semicolon,
}
