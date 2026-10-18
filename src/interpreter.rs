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

    pub fn execute(&mut self, statement: Statement) {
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
                *self.variables.get(&name).expect("Variable does not exist")
            }

            _ => panic!("Expression not supported yet"),
        }
    }
}
