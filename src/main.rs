use std::env::args;
use std::error::Error;
use crate::expression::Expression;
use crate::token::Tokenizer;

mod token;
mod expression;

fn main() {
    let input = String::from_iter(args().skip(1));

    if let Err(e) = app(input.as_str()) {
        eprintln!("[error] {}", e);
    }
}

fn app(input: &str) -> Result<(), Box<dyn Error>> {
    println!("{}", input);

    let mut tokenizer = Tokenizer::new();
    let tokens = tokenizer.tokenize(input)?;
    println!("{:?}", tokens);

    let expression_tree = Expression::new(tokens)?;
    println!("{:?}", expression_tree);

    let decimal_result = expression_tree.decimal_result();
    println!("{}", decimal_result);

    Ok(())
}

#[cfg(test)]
mod test {
    use crate::token::*;
    use crate::expression::*;

    #[test]
    fn test() {
        let mut tokenizer = Tokenizer::new();
        let input = "3 * (6 - 2) + 2 ^ (3 ^ 2)";
        let left_1 = tokenizer.tokenize(input).unwrap();

        let right_1 = vec![
            Token::Integer(3),
            Token::Product,
            Token::LParen,
            Token::Integer(6),
            Token::Subtraction,
            Token::Integer(2),
            Token::RParen,
            Token::Sum,
            Token::Integer(2),
            Token::Exponent,
            Token::LParen,
            Token::Integer(3),
            Token::Exponent,
            Token::Integer(2),
            Token::RParen
        ];

        let left_2 = Expression::new(right_1.clone()).unwrap();

        let right_2 = Expression::Sum(
            Box::new(Expression::Product(
                Box::new(Expression::Integer(3)),
                Box::new(Expression::Subtraction(
                    Box::new(Expression::Integer(6)),
                    Box::new(Expression::Integer(2))
                ))
            )),
            Box::new(Expression::Exponent(
                Box::new(Expression::Integer(2)),
                Box::new(Expression::Exponent(
                    Box::new(Expression::Integer(3)),
                    Box::new(Expression::Integer(2))
                ))
            ))
        );

        let left_3 = right_2.clone().decimal_result();
        let right_3 = 524f32;

        assert_eq!(left_1, right_1);
        assert_eq!(left_2, right_2);
        assert_eq!(left_3, right_3);
    }
}
