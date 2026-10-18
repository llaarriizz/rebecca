use crate::lexing::Token;
use crate::parser::{Expression, Statement};
use std::collections::HashMap;

pub struct Interpreter {
    variables: HashMap<String, i32>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
        }
    }

    pub fn execute(&mut self, statements: Vec<Statement>) {
        for statement in statements {
            self.execute_statement(statement);
        }
    }

    fn execute_statement(&mut self, statement: Statement) {
        match statement {
            Statement::VariableDeclaration {
                var_type: _,
                name,
                value,
            } => {
                let value = self.evaluate(value);

                self.variables.insert(name, value);
            }

            Statement::Boom(expression) => {
                let value = self.evaluate(expression);

                println!("{}", value);
            }
        }
    }

    fn evaluate(&self, expression: Expression) -> i32 {
        match expression {
            Expression::Number(number) => number,

            Expression::Identifier(name) => {
                *self
                    .variables
                    .get(&name)
                    .unwrap_or_else(|| panic!("Variable '{}' does not exist choom!", name))
            }

            Expression::Binary {
                left,
                operator,
                right,
            } => {
                let left = self.evaluate(*left);
                let right = self.evaluate(*right);

                match operator {
                    Token::Plus => left + right,
                    Token::Minus => left - right,
                    Token::Multiply => left * right,
                    Token::Divide => {
                        if right == 0 {
                            panic!("choom you can't divide by zero!");
                        }
                        left / right
                    }
                    other => panic!("Unknown operator {:?} choom!", other),
                }
            }
        }
    }
}
