use crate::lexing::Token;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Int,
    Float,
    Bool,
    String,
    Void,
}

impl Type {
    pub fn from_token(token: &Token) -> Option<Self> {
        match token {
            Token::Int => Some(Type::Int),
            Token::Float => Some(Type::Float),
            Token::Bool => Some(Type::Bool),
            Token::String => Some(Type::String),
            Token::Void => Some(Type::Void),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Type::Int => "just_int_preem",
            Type::Float => "just_float_preem",
            Type::Bool => "just_bool_preem",
            Type::String => "just_string_preem",
            Type::Void => "just_void_preem",
        }
    }
}
