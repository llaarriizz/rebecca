use crate::lexing::Token;
use crate::types::Type;

#[derive(Debug, Clone)]
pub enum Expression {
    Number(i32),
    FloatLiteral(f64),
    StringLiteral(String),
    Bool(bool),
    Identifier(String),
    Binary {
        left: Box<Expression>,
        operator: Token,
        right: Box<Expression>,
    },
    Unary {
        operator: Token,
        operand: Box<Expression>,
    },
    FunctionCall {
        name: String,
        args: Vec<Expression>,
    },
}

#[derive(Debug, Clone)]
pub enum Statement {
    VariableDeclaration {
        var_type: Type,
        name: String,
        value: Expression,
    },

    Assignment {
        name: String,
        value: Expression,
    },

    Boom(Expression),

    Block(Vec<Statement>),

    If {
        branches: Vec<(Expression, Vec<Statement>)>,
        else_body: Option<Vec<Statement>>,
    },

    While {
        condition: Expression,
        body: Vec<Statement>,
    },

    Break,

    Return(Option<Expression>),

    FunctionDeclaration {
        name: String,
        params: Vec<(String, Type)>,
        return_type: Type,
        body: Vec<Statement>,
    },

    Expression(Expression),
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

    fn peek(&self, offset: usize) -> Option<&Token> {
        self.tokens.get(self.position + offset)
    }

    fn advance(&mut self) {
        self.position += 1;
    }

    fn expect(&mut self, expected: &Token) {
        match self.current() {
            Some(token) if token == expected => {}
            other => panic!("Expected {:?}, got {:?} choom!", expected, other),
        }
    }

    fn expect_semicolon(&mut self) {
        self.expect(&Token::Semicolon);
        self.advance();
    }

    fn parse_type(&mut self, allow_void: bool) -> Type {
        match self.current().and_then(Type::from_token) {
            Some(Type::Void) if !allow_void => panic!(
                "just_void_preem is only for a gig return type, got {:?} choom!",
                self.current()
            ),
            Some(kind) => {
                self.advance();
                kind
            }
            None => panic!(
                "Expected just_int_preem, just_float_preem, just_bool_preem, just_string_preem or just_void_preem, got {:?} choom!",
                self.current()
            ),
        }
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

            Some(token)
                if matches!(
                    token,
                    Token::Int | Token::Float | Token::Bool | Token::String | Token::Void
                ) =>
            {
                self.parse_variable()
            }

            Some(Token::Huh) => self.parse_if(),

            Some(Token::KeepAtIt) => self.parse_while(),

            Some(Token::StopIt) => self.parse_break(),

            Some(Token::SendBack) => self.parse_return(),

            Some(Token::Gig) => self.parse_function(),

            Some(Token::LeftBrace) => Statement::Block(self.parse_block()),

            Some(Token::Identifier(name)) if matches!(self.peek(1), Some(Token::Equals)) => {
                let name = name.clone();
                self.advance();
                self.advance();
                let value = self.parse_expression();
                self.expect_semicolon();
                Statement::Assignment { name, value }
            }

            Some(
                Token::Identifier(_)
                | Token::Number(_)
                | Token::FloatLiteral(_)
                | Token::StringLiteral(_)
                | Token::Nova
                | Token::Flatline
                | Token::LeftParen
                | Token::Bang,
            ) => {
                let expression = self.parse_expression();
                self.expect_semicolon();
                Statement::Expression(expression)
            }

            other => panic!("Unexpected token {:?} choom!", other),
        }
    }

    fn parse_variable(&mut self) -> Statement {
        // Get the type: just_int_preem
        let var_type = self.parse_type(false);

        // Get the variable name: x
        let name = match self.current() {
            Some(Token::Identifier(name)) => name.clone(),
            other => panic!("Expected an identifier got {:?} u dumbass", other),
        };
        self.advance();

        // Expect =
        self.expect(&Token::Equals);
        self.advance();

        // Get the value: 20
        let value = self.parse_expression();

        // Expect ;
        self.expect_semicolon();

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
        let expression = self.parse_parenthesized_expression();

        // ;
        self.expect_semicolon();

        Statement::Boom(expression)
    }

    fn parse_parenthesized_expression(&mut self) -> Expression {
        self.expect(&Token::LeftParen);
        self.advance();

        let expression = self.parse_expression();

        self.expect(&Token::RightParen);
        self.advance();

        expression
    }

    fn parse_block(&mut self) -> Vec<Statement> {
        self.expect(&Token::LeftBrace);
        self.advance();

        let mut statements = Vec::new();
        loop {
            match self.current() {
                Some(Token::RightBrace) => {
                    self.advance();
                    return statements;
                }
                Some(_) => statements.push(self.parse_statement()),
                None => panic!("Expected '}}' but got end of file choom!"),
            }
        }
    }

    fn parse_if(&mut self) -> Statement {
        self.advance(); // huh

        let condition = self.parse_parenthesized_expression();
        let body = self.parse_block();

        let mut branches = vec![(condition, body)];
        let mut else_body = None;

        while matches!(self.current(), Some(Token::Whatif)) {
            self.advance();

            let condition = self.parse_parenthesized_expression();
            let body = self.parse_block();
            branches.push((condition, body));
        }

        if matches!(self.current(), Some(Token::Nah)) {
            self.advance();
            else_body = Some(self.parse_block());
        }

        Statement::If { branches, else_body }
    }

    fn parse_while(&mut self) -> Statement {
        self.advance(); // keepAtIt

        let condition = self.parse_parenthesized_expression();
        let body = self.parse_block();

        Statement::While { condition, body }
    }

    fn parse_break(&mut self) -> Statement {
        self.advance(); // stopIt
        self.expect_semicolon();

        Statement::Break
    }

    fn parse_return(&mut self) -> Statement {
        self.advance(); // sendBack

        let value = if matches!(self.current(), Some(Token::Semicolon)) {
            None
        } else {
            Some(self.parse_expression())
        };

        self.expect_semicolon();

        Statement::Return(value)
    }

    fn parse_function(&mut self) -> Statement {
        self.advance(); // gig

        let name = match self.current() {
            Some(Token::Identifier(name)) => name.clone(),
            other => panic!("Expected a gig name, got {:?} choom!", other),
        };
        self.advance();

        self.expect(&Token::LeftParen);
        self.advance();

        let mut params = Vec::new();
        if !matches!(self.current(), Some(Token::RightParen)) {
            loop {
                let param_type = self.parse_type(false);

                let name = match self.current() {
                    Some(Token::Identifier(name)) => name.clone(),
                    other => panic!("Expected a parameter name, got {:?} choom!", other),
                };
                self.advance();

                params.push((name, param_type));

                if matches!(self.current(), Some(Token::Comma)) {
                    self.advance();
                } else {
                    break;
                }
            }
        }

        self.expect(&Token::RightParen);
        self.advance();

        if !matches!(self.current(), Some(Token::Arrow)) {
            panic!("gig '{}' must declare a return type with -> choom!", name);
        }
        self.advance();
        let return_type = self.parse_type(true);

        let body = self.parse_block();

        Statement::FunctionDeclaration {
            name,
            params,
            return_type,
            body,
        }
    }

    fn parse_expression(&mut self) -> Expression {
        self.parse_equality()
    }

    fn parse_equality(&mut self) -> Expression {
        let mut left = self.parse_comparison();

        loop {
            match self.current() {
                Some(Token::EqualsEquals) | Some(Token::BangEquals) => {
                    let operator = self.current().unwrap().clone();
                    self.advance();
                    let right = self.parse_comparison();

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

    fn parse_comparison(&mut self) -> Expression {
        let mut left = self.parse_term();

        loop {
            match self.current() {
                Some(Token::Less)
                | Some(Token::Greater)
                | Some(Token::LessEquals)
                | Some(Token::GreaterEquals) => {
                    let operator = self.current().unwrap().clone();
                    self.advance();
                    let right = self.parse_term();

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
        let mut left = self.parse_unary();

        loop {
            match self.current() {
                Some(Token::Multiply) | Some(Token::Divide) => {
                    let operator = self.current().unwrap().clone();
                    self.advance();
                    let right = self.parse_unary();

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

    fn parse_unary(&mut self) -> Expression {
        if matches!(self.current(), Some(Token::Bang)) {
            let operator = self.current().unwrap().clone();
            self.advance();
            let operand = self.parse_unary();

            Expression::Unary {
                operator,
                operand: Box::new(operand),
            }
        } else {
            self.parse_primary()
        }
    }

    fn parse_primary(&mut self) -> Expression {
        match self.current() {
            Some(Token::Number(number)) => {
                let value = *number;
                self.advance();

                Expression::Number(value)
            }

            Some(Token::FloatLiteral(number)) => {
                let value = *number;
                self.advance();

                Expression::FloatLiteral(value)
            }

            Some(Token::StringLiteral(value)) => {
                let value = value.clone();
                self.advance();

                Expression::StringLiteral(value)
            }

            Some(Token::Nova) => {
                self.advance();
                Expression::Bool(true)
            }

            Some(Token::Flatline) => {
                self.advance();
                Expression::Bool(false)
            }

            Some(Token::Identifier(name)) => {
                let name = name.clone();
                self.advance();

                if matches!(self.current(), Some(Token::LeftParen)) {
                    self.advance();

                    let mut args = Vec::new();
                    if !matches!(self.current(), Some(Token::RightParen)) {
                        loop {
                            args.push(self.parse_expression());

                            if matches!(self.current(), Some(Token::Comma)) {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }

                    self.expect(&Token::RightParen);
                    self.advance();

                    Expression::FunctionCall { name, args }
                } else {
                    Expression::Identifier(name)
                }
            }

            Some(Token::LeftParen) => {
                self.advance();

                let expression = self.parse_expression();

                self.expect(&Token::RightParen);
                self.advance();

                expression
            }

            other => panic!("Expected an expression but got {:?} choom!", other),
        }
    }
}
