use logos::Logos;

#[derive(Logos, Debug, PartialEq, Clone)]
#[logos(skip r"[ \t\n\f]+")] //ignore this regex pattern between tokens
pub enum Token {
    // types
    #[token("just_int_preem")]
    Int,

    #[token("just_float_preem")]
    Float,

    #[token("just_bool_preem")]
    Bool,

    #[token("just_string_preem")]
    String,

    #[token("just_void_preem")]
    Void,

    //print function
    #[token("boom")]
    Boom,

    // boolean literals
    #[token("nova")]
    Nova,

    #[token("flatline")]
    Flatline,

    // control flow
    #[token("huh")]
    Huh,

    #[token("whatif")]
    Whatif,

    #[token("nah")]
    Nah,

    #[token("stopIt")]
    StopIt,

    #[token("gig")]
    Gig,

    // support syntax: a loop for stopIt to break, and a return for gig
    #[token("keepAtIt")]
    KeepAtIt,

    #[token("sendBack")]
    SendBack,

    // punctuation
    #[token("(")]
    LeftParen,

    #[token(")")]
    RightParen,

    #[token("{")]
    LeftBrace,

    #[token("}")]
    RightBrace,

    #[token(",")]
    Comma,

    #[token(";")]
    Semicolon,

    #[token("->")]
    Arrow,

    #[regex("[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_string())]
    Identifier(String),

    #[regex("[0-9]+", |lex| lex.slice().parse::<i32>().unwrap())]
    Number(i32),

    #[regex(r"[0-9]+\.[0-9]+", |lex| lex.slice().parse::<f64>().unwrap())]
    FloatLiteral(f64),

    #[regex(r#""[^"]*""#, |lex| lex.slice()[1..lex.slice().len() - 1].to_string())]
    StringLiteral(String),

    #[token("=")]
    Equals,

    #[token("==")]
    EqualsEquals,

    #[token("!=")]
    BangEquals,

    #[token("<")]
    Less,

    #[token(">")]
    Greater,

    #[token("<=")]
    LessEquals,

    #[token(">=")]
    GreaterEquals,

    #[token("!")]
    Bang,

    #[token("+")]
    Plus,

    #[token("-")]
    Minus,

    #[token("*")]
    Multiply,

    #[token("/")]
    Divide,
}
