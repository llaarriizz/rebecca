use crate::lexing::Token;
use crate::parser::{Expression, Statement};
use crate::types::Type;
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i32),
    Float(f64),
    Str(String),
    Bool(bool),
    Void,
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Int(number) => write!(f, "{}", number),
            Value::Float(number) => write!(f, "{:?}", number),
            Value::Str(text) => write!(f, "{}", text),
            Value::Bool(value) => write!(f, "{}", if *value { "true" } else { "false" }),
            Value::Void => Ok(()),
        }
    }
}

#[derive(Debug)]
struct Function {
    params: Vec<(String, Type)>,
    return_type: Type,
    body: Vec<Statement>,
}

enum Flow {
    Normal,
    Break,
    Return(Value),
}

pub struct Interpreter {
    scopes: Vec<HashMap<String, Value>>,
    functions: HashMap<String, Function>,
    return_types: Vec<Type>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
            functions: HashMap::new(),
            return_types: Vec::new(),
        }
    }

    fn type_of(value: &Value) -> Type {
        match value {
            Value::Int(_) => Type::Int,
            Value::Float(_) => Type::Float,
            Value::Str(_) => Type::String,
            Value::Bool(_) => Type::Bool,
            Value::Void => Type::Void,
        }
    }

    fn check_type(value: &Value, expected: Type, context: &str) {
        let actual = Self::type_of(value);
        if actual != expected {
            panic!(
                "{}: expected {}, got {} choom!",
                context,
                expected.name(),
                actual.name()
            );
        }
    }

    fn lookup(&self, name: &str) -> Option<&Value> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }

    fn assign(&mut self, name: &str, value: Value) {
        for scope in self.scopes.iter_mut().rev() {
            if scope.contains_key(name) {
                scope.insert(name.to_string(), value);
                return;
            }
        }

        panic!("Variable '{}' does not exist choom!", name);
    }

    pub fn execute(&mut self, statements: Vec<Statement>) {
        match self.execute_block(&statements) {
            Flow::Normal => {}
            Flow::Break => panic!("stopIt only works inside keepAtIt choom!"),
            Flow::Return(_) => panic!("sendBack only works inside a gig choom!"),
        }
    }

    fn execute_block(&mut self, statements: &[Statement]) -> Flow {
        for statement in statements {
            let flow = self.execute_statement(statement);
            if !matches!(flow, Flow::Normal) {
                return flow;
            }
        }

        Flow::Normal
    }

    fn execute_statement(&mut self, statement: &Statement) -> Flow {
        match statement {
            Statement::VariableDeclaration {
                var_type,
                name,
                value,
            } => {
                let value = self.evaluate(value);
                Self::check_type(&value, *var_type, &format!("declaration of '{}'", name));
                self.scopes
                    .last_mut()
                    .unwrap()
                    .insert(name.clone(), value);
                Flow::Normal
            }

            Statement::Assignment { name, value } => {
                let value = self.evaluate(value);
                let expected = match self.lookup(name) {
                    Some(existing) => Self::type_of(existing),
                    None => panic!("Variable '{}' does not exist choom!", name),
                };
                Self::check_type(&value, expected, &format!("assignment to '{}'", name));
                self.assign(name, value);
                Flow::Normal
            }

            Statement::Boom(expression) => {
                let value = self.evaluate(expression);
                println!("{}", value);
                Flow::Normal
            }

            Statement::Expression(expression) => {
                self.evaluate(expression);
                Flow::Normal
            }

            Statement::Block(statements) => self.execute_block(statements),

            Statement::FunctionDeclaration {
                name,
                params,
                return_type,
                body,
            } => {
                self.functions.insert(
                    name.clone(),
                    Function {
                        params: params.clone(),
                        return_type: *return_type,
                        body: body.clone(),
                    },
                );
                Flow::Normal
            }

            Statement::Break => Flow::Break,

            Statement::Return(value) => {
                let expected = match self.return_types.last() {
                    Some(kind) => *kind,
                    None => panic!("sendBack only works inside a gig choom!"),
                };

                let value = match value {
                    Some(expression) => {
                        let value = self.evaluate(expression);
                        Self::check_type(&value, expected, "sendBack");
                        value
                    }
                    None => {
                        if expected != Type::Void {
                            panic!("sendBack needs a {} choom!", expected.name());
                        }
                        Value::Void
                    }
                };

                Flow::Return(value)
            }

            Statement::If { branches, else_body } => {
                for (condition, body) in branches {
                    match self.evaluate(condition) {
                        Value::Bool(true) => return self.execute_block(body),
                        Value::Bool(false) => {}
                        other => panic!(
                            "huh/whatif need a nova or flatline condition, got {} choom!",
                            Self::type_of(&other).name()
                        ),
                    }
                }

                match else_body {
                    Some(body) => self.execute_block(body),
                    None => Flow::Normal,
                }
            }

            Statement::While { condition, body } => {
                loop {
                    match self.evaluate(condition) {
                        Value::Bool(true) => {}
                        Value::Bool(false) => break,
                        other => panic!(
                            "keepAtIt needs a nova or flatline condition, got {} choom!",
                            Self::type_of(&other).name()
                        ),
                    }

                    match self.execute_block(body) {
                        Flow::Normal => {}
                        Flow::Break => break,
                        flow @ Flow::Return(_) => return flow,
                    }
                }

                Flow::Normal
            }
        }
    }

    fn evaluate(&mut self, expression: &Expression) -> Value {
        match expression {
            Expression::Number(number) => Value::Int(*number),

            Expression::FloatLiteral(number) => Value::Float(*number),

            Expression::StringLiteral(text) => Value::Str(text.clone()),

            Expression::Bool(value) => Value::Bool(*value),

            Expression::Identifier(name) => self
                .lookup(name)
                .cloned()
                .unwrap_or_else(|| panic!("Variable '{}' does not exist choom!", name)),

            Expression::Unary { operator, operand } => {
                let value = self.evaluate(operand);

                match operator {
                    Token::Bang => match value {
                        Value::Bool(value) => Value::Bool(!value),
                        other => panic!(
                            "'!' needs nova or flatline, got {} choom!",
                            Self::type_of(&other).name()
                        ),
                    },
                    other => panic!("Unknown unary operator {:?} choom!", other),
                }
            }

            Expression::Binary {
                left,
                operator,
                right,
            } => {
                let left = self.evaluate(left);
                let right = self.evaluate(right);

                self.apply_binary(left, operator, right)
            }

            Expression::FunctionCall { name, args } => self.call_function(name, args),
        }
    }

    fn apply_binary(&self, left: Value, operator: &Token, right: Value) -> Value {
        match operator {
            Token::EqualsEquals | Token::BangEquals => {
                if Self::type_of(&left) != Self::type_of(&right) {
                    panic!(
                        "can't compare {} with {} choom!",
                        Self::type_of(&left).name(),
                        Self::type_of(&right).name()
                    );
                }

                let equal = left == right;
                if operator == &Token::EqualsEquals {
                    Value::Bool(equal)
                } else {
                    Value::Bool(!equal)
                }
            }

            Token::Plus => match (&left, &right) {
                (Value::Int(left), Value::Int(right)) => Value::Int(left + right),
                (Value::Float(left), Value::Float(right)) => Value::Float(left + right),
                (Value::Str(left), Value::Str(right)) => Value::Str(format!("{}{}", left, right)),
                _ => panic!(
                    "can't add {} and {} choom!",
                    Self::type_of(&left).name(),
                    Self::type_of(&right).name()
                ),
            },

            Token::Minus | Token::Multiply | Token::Divide => match (&left, &right) {
                (Value::Int(left), Value::Int(right)) => match operator {
                    Token::Minus => Value::Int(left - right),
                    Token::Multiply => Value::Int(left * right),
                    Token::Divide => {
                        if *right == 0 {
                            panic!("choom you can't divide by zero!");
                        }
                        Value::Int(left / right)
                    }
                    _ => unreachable!(),
                },
                (Value::Float(left), Value::Float(right)) => match operator {
                    Token::Minus => Value::Float(left - right),
                    Token::Multiply => Value::Float(left * right),
                    Token::Divide => {
                        if *right == 0.0 {
                            panic!("choom you can't divide by zero!");
                        }
                        Value::Float(left / right)
                    }
                    _ => unreachable!(),
                },
                _ => panic!(
                    "can't do math with {} and {} choom!",
                    Self::type_of(&left).name(),
                    Self::type_of(&right).name()
                ),
            },

            Token::Less | Token::Greater | Token::LessEquals | Token::GreaterEquals => {
                match (&left, &right) {
                    (Value::Int(left), Value::Int(right)) => match operator {
                        Token::Less => Value::Bool(left < right),
                        Token::Greater => Value::Bool(left > right),
                        Token::LessEquals => Value::Bool(left <= right),
                        Token::GreaterEquals => Value::Bool(left >= right),
                        _ => unreachable!(),
                    },
                    (Value::Float(left), Value::Float(right)) => match operator {
                        Token::Less => Value::Bool(left < right),
                        Token::Greater => Value::Bool(left > right),
                        Token::LessEquals => Value::Bool(left <= right),
                        Token::GreaterEquals => Value::Bool(left >= right),
                        _ => unreachable!(),
                    },
                    _ => panic!(
                        "can't compare {} and {} choom!",
                        Self::type_of(&left).name(),
                        Self::type_of(&right).name()
                    ),
                }
            }

            other => panic!("Unknown operator {:?} choom!", other),
        }
    }

    fn call_function(&mut self, name: &str, args: &[Expression]) -> Value {
        let (params, return_type, body) = match self.functions.get(name) {
            Some(function) => (
                function.params.clone(),
                function.return_type,
                function.body.clone(),
            ),
            None => panic!("gig '{}' does not exist choom!", name),
        };

        if args.len() != params.len() {
            panic!(
                "gig '{}' wants {} arguments but got {} choom!",
                name,
                params.len(),
                args.len()
            );
        }

        let values: Vec<Value> = args.iter().map(|arg| self.evaluate(arg)).collect();

        for ((param_name, param_type), value) in params.iter().zip(&values) {
            Self::check_type(
                value,
                *param_type,
                &format!("gig '{}' parameter '{}'", name, param_name),
            );
        }

        let mut scope = HashMap::new();
        for ((param_name, _), value) in params.into_iter().zip(values) {
            scope.insert(param_name, value);
        }

        self.scopes.push(scope);
        self.return_types.push(return_type);

        let flow = self.execute_block(&body);

        self.return_types.pop();
        self.scopes.pop();

        match flow {
            Flow::Return(value) => {
                Self::check_type(&value, return_type, &format!("gig '{}' sendBack", name));
                value
            }
            Flow::Normal => {
                if return_type == Type::Void {
                    Value::Void
                } else {
                    panic!(
                        "gig '{}' must sendBack a {} choom!",
                        name,
                        return_type.name()
                    );
                }
            }
            Flow::Break => panic!("stopIt only works inside keepAtIt choom!"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexing::Token;
    use crate::parser::Parser;
    use logos::Logos;

    fn run(source: &str) -> Interpreter {
        let mut lexer = Token::lexer(source);
        let tokens: Vec<Token> = lexer.by_ref().map(|token| token.expect("lex error")).collect();

        let mut parser = Parser::new(tokens);
        let ast = parser.parse();

        let mut interpreter = Interpreter::new();
        interpreter.execute(ast);
        interpreter
    }

    fn value(interpreter: &Interpreter, name: &str) -> Value {
        interpreter.lookup(name).cloned().unwrap()
    }

    #[test]
    fn booleans_and_comparisons() {
        let interpreter = run(
            r#"
            just_bool_preem yes = nova;
            just_bool_preem no = flatline;
            just_bool_preem negated = !flatline;
            just_bool_preem smaller = 1 < 2;
            just_bool_preem equal = 2 + 3 * 4 == 14;
            just_bool_preem different = 10 != 10;
            just_int_preem total = 2 + 3 * 4;
            "#,
        );

        assert_eq!(value(&interpreter, "yes"), Value::Bool(true));
        assert_eq!(value(&interpreter, "no"), Value::Bool(false));
        assert_eq!(value(&interpreter, "negated"), Value::Bool(true));
        assert_eq!(value(&interpreter, "smaller"), Value::Bool(true));
        assert_eq!(value(&interpreter, "equal"), Value::Bool(true));
        assert_eq!(value(&interpreter, "different"), Value::Bool(false));
        assert_eq!(value(&interpreter, "total"), Value::Int(14));
    }

    #[test]
    fn floats_are_real_values() {
        let interpreter = run(
            r#"
            just_float_preem sum = 3.5 + 1.5;
            just_float_preem half = 9.0 / 2.0;
            just_float_preem product = 2.0 * 3.0;
            just_bool_preem smaller = 1.5 < 2.0;
            "#,
        );

        assert_eq!(value(&interpreter, "sum"), Value::Float(5.0));
        assert_eq!(value(&interpreter, "half"), Value::Float(4.5));
        assert_eq!(value(&interpreter, "product"), Value::Float(6.0));
        assert_eq!(value(&interpreter, "smaller"), Value::Bool(true));
    }

    #[test]
    fn if_whatif_nah() {
        let interpreter = run(
            r#"
            gig pick(just_int_preem n) -> just_int_preem {
                huh (n == 1) { sendBack 10; }
                whatif (n == 2) { sendBack 20; }
                nah { sendBack 30; }
            }

            just_int_preem a = pick(1);
            just_int_preem b = pick(2);
            just_int_preem c = pick(9);
            "#,
        );

        assert_eq!(value(&interpreter, "a"), Value::Int(10));
        assert_eq!(value(&interpreter, "b"), Value::Int(20));
        assert_eq!(value(&interpreter, "c"), Value::Int(30));
    }

    #[test]
    fn loop_with_stop_it() {
        let interpreter = run(
            r#"
            just_int_preem i = 0;
            keepAtIt (nova) {
                i = i + 1;
                huh (i == 3) { stopIt; }
            }
            "#,
        );

        assert_eq!(value(&interpreter, "i"), Value::Int(3));
    }

    #[test]
    fn gigs_have_their_own_scope_and_can_recurse() {
        let interpreter = run(
            r#"
            gig add(just_int_preem a, just_int_preem b) -> just_int_preem {
                sendBack a + b;
            }
            gig fact(just_int_preem n) -> just_int_preem {
                huh (n == 0) { sendBack 1; }
                sendBack n * fact(n - 1);
            }
            just_int_preem total = add(20, 22);
            just_int_preem factorial = fact(5);
            "#,
        );

        assert_eq!(value(&interpreter, "total"), Value::Int(42));
        assert_eq!(value(&interpreter, "factorial"), Value::Int(120));
    }

    #[test]
    fn return_propagates_out_of_a_loop() {
        let interpreter = run(
            r#"
            gig find() -> just_int_preem {
                just_int_preem i = 0;
                keepAtIt (nova) {
                    i = i + 1;
                    huh (i == 4) { sendBack i; }
                }
            }
            just_int_preem found = find();
            "#,
        );

        assert_eq!(value(&interpreter, "found"), Value::Int(4));
    }

    #[test]
    fn void_gig_can_return_nothing() {
        let interpreter = run(
            r#"
            gig announce(just_string_preem text) -> just_void_preem {
                just_string_preem copy = text;
                sendBack;
            }
            announce("choom");
            "#,
        );

        assert!(interpreter.lookup("copy").is_none());
    }

    #[test]
    #[should_panic(expected = "declaration of 'x': expected just_int_preem, got just_bool_preem")]
    fn declaration_type_is_checked() {
        run("just_int_preem x = nova;");
    }

    #[test]
    #[should_panic(expected = "assignment to 'x': expected just_int_preem, got just_string_preem")]
    fn assignment_type_is_checked() {
        run("just_int_preem x = 1; x = \"nope\";");
    }

    #[test]
    #[should_panic(expected = "gig 'add' parameter 'b': expected just_int_preem, got just_bool_preem")]
    fn parameter_type_is_checked() {
        run(
            r#"
            gig add(just_int_preem a, just_int_preem b) -> just_int_preem { sendBack a + b; }
            just_int_preem x = add(1, nova);
            "#,
        );
    }

    #[test]
    #[should_panic(expected = "sendBack: expected just_int_preem, got just_string_preem")]
    fn return_type_is_checked() {
        run(
            r#"
            gig wrong() -> just_int_preem { sendBack "nope"; }
            just_int_preem x = wrong();
            "#,
        );
    }

    #[test]
    #[should_panic(expected = "gig 'wrong' must sendBack a just_int_preem")]
    fn non_void_gig_must_return() {
        run(
            r#"
            gig wrong() -> just_int_preem {
                just_int_preem y = 1;
            }
            just_int_preem x = wrong();
            "#,
        );
    }

    #[test]
    #[should_panic(expected = "can't add just_int_preem and just_float_preem")]
    fn number_types_do_not_mix() {
        run("just_float_preem x = 1 + 2.0;");
    }

    #[test]
    #[should_panic(expected = "can't compare just_int_preem with just_float_preem")]
    fn comparing_different_types_is_rejected() {
        run("just_bool_preem x = 1 == 1.0;");
    }

    #[test]
    #[should_panic(expected = "gig 'f' must declare a return type with ->")]
    fn return_type_is_mandatory() {
        run("gig f() { sendBack 1; }");
    }

    #[test]
    #[should_panic(expected = "sendBack: expected just_void_preem, got just_int_preem")]
    fn void_gig_cannot_return_a_value() {
        run("gig f() -> just_void_preem { sendBack 1; } f();");
    }

    #[test]
    #[should_panic(expected = "just_void_preem is only for a gig return type")]
    fn void_is_not_a_variable_type() {
        run("just_void_preem x = 1;");
    }
}
