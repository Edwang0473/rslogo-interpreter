//! expr parser

use chumsky::{input::ValueInput, prelude::*};
use crate::{token::Token, unit_type::*};

#[derive(Clone,Debug)]
pub enum Expr {
    Unit(UnitType),
    Call {
        address: usize,
        args: Vec<Expr>,
    },
    Function {
        address:usize,
        args: Vec<usize>,
        commands: Vec<Expr>,
    },
    If {
        condition: Box<Expr>,
        command: Vec<Expr>,
    },
    While {
        condition: Box<Expr>,
        command: Vec<Expr>,
    },
    Let {
        address:usize,
        value: Box<Expr>,
    },
    AddAssign {
        address:usize,
        value: Box<Expr>,
    },
    Binary {
        math_op: MathOperation,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Newline,
}
pub fn build_ast<'s, I>(
) -> impl Parser<'s, I, Vec<Expr>, extra::Err<Rich<'s, Token>>> + Clone
where
    I: ValueInput<'s, Token = Token, Span = SimpleSpan>,
{
    recursive(|expression| {
        let parse_binary_operation = recursive(|binary_operation_parser| {
            let parse_operation = select! {
                Token::MathOperation(op) => op,
            };
            let parse_unit = select! {
                Token::Unit(unit) => Expr::Unit(unit),
            };
            let binary_expression = parse_operation
                .then(binary_operation_parser.clone())
                .then(binary_operation_parser)
                .map(|((operation, left_operand), right_operand)| Expr::Binary {
                    math_op: operation,
                    left: Box::new(left_operand),
                    right: Box::new(right_operand),
                });
            parse_unit.or(binary_expression).boxed()
        });

        let parse_custom_function = select! {
            Token::CustomFunction(addr) => addr,
        };
        let parse_variable = select! {
            Token::MarkVariable(addr) => addr,
        };

        let parse_inline_expression = recursive(|_| {
            let parse_let = just(Token::Make)
                .ignore_then(parse_variable)
                .then(parse_binary_operation.clone())
                .then_ignore(just(Token::Enter).or_not())
                .map(|(addr, value)| Expr::Let {
                    address: addr,
                    value: Box::new(value),
                });
            let parse_add_assign = just(Token::AddAssign)
                .ignore_then(parse_variable)
                .then(parse_binary_operation.clone())
                .then_ignore(just(Token::Enter).or_not())
                .map(|(addr, value)| Expr::AddAssign {
                    address: addr,
                    value: Box::new(value),
                });
            let parse_function_call = parse_custom_function
                .then(parse_binary_operation.clone().repeated().collect::<Vec<_>>())
                .then_ignore(just(Token::Enter).or_not())
                .map(|(addr, args)| Expr::Call { address: addr, args });

            just(Token::Enter)
                .to(Expr::Newline)
                .or(parse_let)
                .or(parse_add_assign)
                .or(parse_function_call)
        });

        let parse_if = just(Token::If)
            .ignore_then(parse_binary_operation.clone())
            .then(
                expression.clone()
                    .repeated()
                    .collect()
                    .delimited_by(just(Token::LeftBracket), just(Token::RightBracket)),
            )
            .map(|(condition, commands)| Expr::If {
                condition: Box::new(condition),
                command: commands,
            });

        let parse_while = just(Token::While)
            .ignore_then(parse_binary_operation)
            .then(
                expression.clone()
                    .repeated()
                    .collect()
                    .delimited_by(just(Token::LeftBracket), just(Token::RightBracket)),
            )
            .map(|(condition, commands)| Expr::While {
                condition: Box::new(condition),
                command: commands,
            });

        let parse_function_definition = just(Token::To)
            .ignore_then(parse_custom_function)
            .then(parse_variable.repeated().collect())
            .then_ignore(just(Token::Enter))
            .then(expression.clone().repeated().collect())
            .then_ignore(just(Token::End))
            .map(|((addr, params), body)| Expr::Function {
                address: addr,
                args: params,
                commands: body,
            });

        parse_if
            .or(parse_while)
            .or(parse_inline_expression)
            .or(parse_function_definition)
    })
    .repeated()
    .collect()
}
