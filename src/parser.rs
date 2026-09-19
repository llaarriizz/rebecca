use crate::lexing::Token;

#[derive(Debug)]
pub enum Statement {
    VariableDeclaration {
        var_type: Token,
        name: String,
        value: i32,
    },
}

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    fn current(&self) -> &Token {
        &self.tokens[self.position]
    }

    fn advance(&mut self) {
        self.position += 1;
    }

    pub fn parse(&mut self) -> Statement {
        let var_type = self.tokens[self.position].clone();
        self.position += 1;

        let name = match &self.tokens[self.position] {
            Token::Identifier(name) => name.clone(),
            _ => panic!("Expected an identifier u dumbass"),
        };
        self.position += 1;

        match &self.tokens[self.position] {
            Token::Equals => {}
            _ => panic!("Expected '=' like come on"),
        };
        self.position += 1;

        let value = match &self.tokens[self.position] {
            Token::Number(number) => *number,
            _ => panic!("Expected a number, no numb choom? "),
        };
        self.position += 1;

        match &self.tokens[self.position] {
            Token::Semicolon => {}
            _ => panic!("Expected ';' not python choom"),
        };

        Statement::VariableDeclaration {
            var_type,
            name,
            value,
        }
    }
}
