use crate::lexing::Token;

#[derive(Debug)]
pub enum Expression {
    Number(i32),
    Identifier(String),

    Binary {
        left: Box<Expression>,
        operator: Token,
        right: Box<Expression>,
    },
}

#[derive(Debug)]
pub enum Statement {
    VariableDeclaration {
        var_type: Token,
        name: String,
        value: Expression,
    },

    Boom(Expression),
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
        match self.current() {
            Token::Boom => self.parse_boom(),

            Token::Int | Token::Float | Token::Bool | Token::String => self.parse_variable(),

            _ => panic!("Unexpected token"),
        }
    }

    fn parse_variable(&mut self) -> Statement {
        // Get the type: just_int_preem
        let var_type = self.current().clone();
        self.advance();

        // Get the variable name: x
        let name = match self.current() {
            Token::Identifier(name) => name.clone(),
            _ => panic!("Expected an identifier u dumbass"),
        };
        self.advance();

        // Expect =
        match self.current() {
            Token::Equals => {}
            _ => panic!("Expected '=' like come on"),
        };
        self.advance();

        // Get the value: 20
        let value = self.parse_expression();

        // Expect ;
        match self.current() {
            Token::Semicolon => {}
            _ => panic!("Expected ';' not python choom"),
        };

        Statement::VariableDeclaration {
            var_type,
            name,
            value,
        }
    }

    fn parse_boom(&mut self) -> Statement {
        // boom
        self.advance();

        // (
        match self.current() {
            Token::LeftParen => {}
            _ => panic!("Expected '(' after boom"),
        };
        self.advance();

        // expression inside ()
        let expression = self.parse_expression();

        // )
        match self.current() {
            Token::RightParen => {}
            _ => panic!("Expected ')' after boom expression"),
        };
        self.advance();

        // ;
        match self.current() {
            Token::Semicolon => {}
            _ => panic!("Expected ';' after boom"),
        };

        Statement::Boom(expression)
    }

    fn parse_expression(&mut self) -> Expression {
        match self.current() {
            Token::Number(number) => {
                let value = *number;
                self.advance();

                Expression::Number(value)
            }

            Token::Identifier(name) => {
                let name = name.clone();
                self.advance();

                Expression::Identifier(name)
            }

            _ => panic!("Expected an expression but got {:?} choom!", self.current()),
        }
    }
}
