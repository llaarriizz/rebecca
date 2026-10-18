use crate::lexing::Token;

#[derive(Debug)]
pub enum Expression {
    Number(i32),
    StringLiteral(String),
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
        #[allow(dead_code)]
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

    fn current(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    fn advance(&mut self) {
        self.position += 1;
    }

    pub fn parse(&mut self) -> Vec<Statement> {
        let mut statements = Vec::new();

        while self.current().is_some() {
            statements.push(self.parse_statement());
        }

        statements
    }

    fn parse_statement(&mut self) -> Statement {
        match self.current() {
            Some(Token::Boom) => self.parse_boom(),

            Some(Token::Int) | Some(Token::Float) | Some(Token::Bool) | Some(Token::String) => {
                self.parse_variable()
            }

            other => panic!("Unexpected token {:?} choom!", other),
        }
    }

    fn parse_variable(&mut self) -> Statement {
        // Get the type: just_int_preem
        let var_type = self.current().unwrap().clone();
        self.advance();

        // Get the variable name: x
        let name = match self.current() {
            Some(Token::Identifier(name)) => name.clone(),
            other => panic!("Expected an identifier got {:?} u dumbass", other),
        };
        self.advance();

        // Expect =
        match self.current() {
            Some(Token::Equals) => {}
            other => panic!("Expected '=' like come on, got {:?}", other),
        };
        self.advance();

        // Get the value: 20
        let value = self.parse_expression();

        // Expect ;
        match self.current() {
            Some(Token::Semicolon) => {}
            other => panic!("Expected ';' not python choom, got {:?}", other),
        };
        self.advance();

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
            Some(Token::LeftParen) => {}
            other => panic!("Expected '(' after boom, got {:?}", other),
        };
        self.advance();

        // expression inside ()
        let expression = self.parse_expression();

        // )
        match self.current() {
            Some(Token::RightParen) => {}
            other => panic!("Expected ')' after boom expression, got {:?}", other),
        };
        self.advance();

        // ;
        match self.current() {
            Some(Token::Semicolon) => {}
            other => panic!("Expected ';' after boom, got {:?}", other),
        };
        self.advance();

        Statement::Boom(expression)
    }

    fn parse_expression(&mut self) -> Expression {
        self.parse_term()
    }

    fn parse_term(&mut self) -> Expression {
        let mut left = self.parse_factor();

        loop {
            match self.current() {
                Some(Token::Plus) | Some(Token::Minus) => {
                    let operator = self.current().unwrap().clone();
                    self.advance();
                    let right = self.parse_factor();

                    left = Expression::Binary {
                        left: Box::new(left),
                        operator,
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        left
    }

    fn parse_factor(&mut self) -> Expression {
        let mut left = self.parse_primary();

        loop {
            match self.current() {
                Some(Token::Multiply) | Some(Token::Divide) => {
                    let operator = self.current().unwrap().clone();
                    self.advance();
                    let right = self.parse_primary();

                    left = Expression::Binary {
                        left: Box::new(left),
                        operator,
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        left
    }

    fn parse_primary(&mut self) -> Expression {
        match self.current() {
            Some(Token::Number(number)) => {
                let value = *number;
                self.advance();

                Expression::Number(value)
            }

            Some(Token::StringLiteral(value)) => {
                let value = value.clone();
                self.advance();

                Expression::StringLiteral(value)
            }

            Some(Token::Identifier(name)) => {
                let name = name.clone();
                self.advance();

                Expression::Identifier(name)
            }

            Some(Token::LeftParen) => {
                self.advance();

                let expression = self.parse_expression();

                match self.current() {
                    Some(Token::RightParen) => {}
                    other => panic!("Expected ')' got {:?}", other),
                };
                self.advance();

                expression
            }

            other => panic!("Expected an expression but got {:?} choom!", other),
        }
    }
}
