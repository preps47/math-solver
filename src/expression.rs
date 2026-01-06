use std::collections::HashMap;
use std::io;
use std::io::ErrorKind;
use crate::token::Token;

#[derive(Clone, Debug, PartialEq)]
pub enum Expression {
    Integer(u32),
    Sum(Box<Expression>, Box<Expression>),
    Subtraction(Box<Expression>, Box<Expression>),
    Product(Box<Expression>, Box<Expression>),
    Division(Box<Expression>, Box<Expression>),
    Exponent(Box<Expression>, Box<Expression>),
}

impl Expression {
    pub fn result(self) -> Expression {
        todo!();
    }

    pub fn decimal_result(self) -> f32 {
        match self {
            Expression::Integer(n) => n as f32,
            Expression::Sum(l, r) => l.decimal_result() + r.decimal_result(),
            Expression::Subtraction(l, r) => l.decimal_result() - r.decimal_result(),
            Expression::Product(l, r) => l.decimal_result() * r.decimal_result(),
            Expression::Division(l, r) => l.decimal_result() / r.decimal_result(),
            Expression::Exponent(l, r) => l.decimal_result().powf(r.decimal_result()),
        }
    }

    pub fn new(tokens: Vec<Token>) -> Result<Expression, io::Error> {
        let mut subtrees = HashMap::new();

        for (indexes, branch) in Self::separate_expressions(tokens.clone())? {
            subtrees.insert(
                indexes,
                Self::create_tree(branch, HashMap::new())?
            );
        }

        Self::create_tree(tokens, subtrees)
    }

    fn create_tree(tokens: Vec<Token>, subtree: HashMap<Vec<usize>, Expression>) -> Result<Expression, io::Error> {
        let mut priority_zero = vec![];
        let mut priority_one = vec![];
        let mut priority_two = vec![];
        let mut expressions: HashMap<Vec<usize>, Expression> = subtree;

        for (i, &token) in tokens.iter().enumerate() {
            if let None = expressions.keys().find(|indexes| indexes.contains(&i)) {
                match token {
                    Token::Integer(n) => { expressions.insert(vec![i], Expression::Integer(n)); },
                    Token::Sum | Token::Subtraction => priority_two.push(i),
                    Token::Product | Token::Division => priority_one.push(i),
                    Token::Exponent => priority_zero.push(i),
                    t => return Err(io::Error::new(
                        ErrorKind::Other,
                        format!("token {:?} cannot be read", t)
                    ))
                }
            }
        }

        for i in priority_zero {
            let mut left_i = expressions
                .keys()
                .find(|indexes| indexes.contains(&(i - 1)))
                .cloned()
                .ok_or(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("cannot find left expression for index {} operator", i)
                ))?;
            let mut right_i = expressions
                .keys()
                .find(|indexes| indexes.contains(&(i + 1)))
                .cloned()
                .ok_or(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("cannot find right expression for index {} operator", i)
                ))?;

            let left = expressions.remove(&left_i).unwrap();
            let right = expressions.remove(&right_i).unwrap();

            left_i.append(&mut right_i);

            match tokens[i] {
                Token::Exponent => {
                    expressions.insert(
                        left_i,
                        Self::create_expression(left, Token::Exponent, right)?
                    );
                },
                t => return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("{:?} is not a priority one operator", t)
                ))
            }
        }

        for i in priority_one {
            let mut left_i = expressions
                .keys()
                .find(|indexes| indexes.contains(&(i - 1)))
                .cloned()
                .ok_or(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("cannot find left expression for index {} operator", i)
                ))?;
            let mut right_i = expressions
                .keys()
                .find(|indexes| indexes.contains(&(i + 1)))
                .cloned()
                .ok_or(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("cannot find right expression for index {} operator", i)
                ))?;

            let left = expressions.remove(&left_i).unwrap();
            let right = expressions.remove(&right_i).unwrap();

            left_i.append(&mut right_i);

            match tokens[i] {
                Token::Product => {
                    expressions.insert(
                        left_i,
                        Self::create_expression(left, Token::Product, right)?
                    );
                },
                Token::Division => {
                    expressions.insert(
                        left_i,
                        Self::create_expression(left, Token::Division, right)?
                    );
                },
                t => return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("{:?} is not a priority one operator", t)
                ))
            }
        }

        for i in priority_two {
            let mut left_i = expressions
                .keys()
                .find(|indexes| indexes.contains(&(i - 1)))
                .cloned()
                .ok_or(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("cannot find left expression for index {} operator", i)
                ))?;
            let mut right_i = expressions
                .keys()
                .find(|indexes| indexes.contains(&(i + 1)))
                .cloned()
                .ok_or(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("cannot find right expression for index {} operator", i)
                ))?;

            let left = expressions.remove(&left_i).unwrap();
            let right = expressions.remove(&right_i).unwrap();

            left_i.append(&mut right_i);

            match tokens[i] {
                Token::Sum => {
                    expressions.insert(
                        left_i,
                        Self::create_expression(left, Token::Sum, right)?
                    );
                }
                Token::Subtraction => {
                    expressions.insert(
                        left_i,
                        Self::create_expression(left, Token::Subtraction, right)?
                    );
                },
                t => return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("{:?} is not a priority one operator", t)
                ))
            }
        }

        let expressions_count = expressions.len();
        if expressions_count == 1 {
            let result = expressions.into_values().next().unwrap();
            Ok(result)
        } else {
            Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("given string has produced {} results", expressions_count)
            ))
        }
    }

    fn separate_expressions(tokens: Vec<Token>) -> Result<HashMap<Vec<usize>, Vec<Token>>, io::Error> {
        let mut result = HashMap::new();
        let mut opened_paren = vec![];

        for (i, &token) in tokens.iter().enumerate() {
            if token == Token::LParen {
                opened_paren.push(i);
            } else if token == Token::RParen {
                match opened_paren.pop() {
                    Some(start) => {
                        result.insert(
                            (start..i + 1).collect(),
                            tokens[start + 1..i].to_vec().clone()
                        );
                    },
                    None => return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        format!("cannot find an opening tag for tag at index \'{}\'", i)
                    ))
                }
            }
        }

        Ok(result)
    }

    fn create_expression(left: Expression, operator: Token, right: Expression) -> Result<Expression, io::Error> {
        let result = match operator {
            Token::Sum => Expression::Sum(
                Box::new(left), Box::new(right)
            ),
            Token::Subtraction => Expression::Subtraction(
                Box::new(left), Box::new(right)
            ),
            Token::Product => Expression::Product(
                Box::new(left), Box::new(right)
            ),
            Token::Division => Expression::Division(
                Box::new(left), Box::new(right)
            ),
            Token::Exponent => Expression::Exponent(
                Box::new(left), Box::new(right)
            ),
            _ => return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("{:?} is not an operator", operator)
            ))
        };

        Ok(result)
    }
}

