use crate::lexing::Token;
use crate::parser::{Expression, Statement};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone)]
pub enum Value {
    Int(i32),
    Str(String),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Int(number) => write!(f, "{}", number),
            Value::Str(text) => write!(f, "{}", text),
        }
    }
}

pub struct Interpreter {
    variables: HashMap<String, Value>,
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

    fn evaluate(&self, expression: Expression) -> Value {
        match expression {
            Expression::Number(number) => Value::Int(number),

            Expression::StringLiteral(text) => Value::Str(text),

            Expression::Identifier(name) => {
                self.variables
                    .get(&name)
                    .cloned()
                    .unwrap_or_else(|| panic!("Variable '{}' does not exist choom!", name))
            }

            Expression::Binary {
                left,
                operator,
                right,
            } => {
                let left = self.evaluate(*left);
                let right = self.evaluate(*right);

                let (Value::Int(left), Value::Int(right)) = (left, right) else {
                    panic!("choom you can only do math on just_int_preem values!");
                };

                match operator {
                    Token::Plus => Value::Int(left + right),
                    Token::Minus => Value::Int(left - right),
                    Token::Multiply => Value::Int(left * right),
                    Token::Divide => {
                        if right == 0 {
                            panic!("choom you can't divide by zero!");
                        }
                        Value::Int(left / right)
                    }
                    other => panic!("Unknown operator {:?} choom!", other),
                }
            }
        }
    }
}
