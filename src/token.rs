use std::error::Error;
use std::io;
use std::io::ErrorKind;

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Token {
    Integer(u32),
    Sum,
    Subtraction,
    Product,
    Division,
    Exponent,
    LParen,
    RParen
}

pub struct Tokenizer {
    position: usize
}

impl Tokenizer {
    pub fn new() -> Self {
        Tokenizer { position: 0 }
    }

    pub fn tokenize(&mut self, input: &str) -> Result<Vec<Token>, Box<dyn Error>> {
        let mut result = vec![];
        let chars: Vec<_> = input.chars().collect();

        while chars.len() > self.position {
            match chars.get(self.position) {
                Some(c) => match c {
                    '0'..='9' => result.push(
                        self.parse_integer(&chars)?
                    ),
                    '+' => {
                        result.push(Token::Sum);
                        self.position += 1;
                    },
                    '-' => {
                        result.push(Token::Subtraction);
                        self.position += 1;
                    },
                    '*' => {
                        result.push(Token::Product);
                        self.position += 1;
                    },
                    '/' => {
                        result.push(Token::Division);
                        self.position += 1;
                    },
                    '^' => {
                        result.push(Token::Exponent);
                        self.position += 1;
                    },
                    '(' => {
                        result.push(Token::LParen);
                        self.position += 1;
                    },
                    ')' => {
                        result.push(Token::RParen);
                        self.position += 1;
                    },
                    ' ' => self.position += 1,
                    _ => return Err(Box::new(io::Error::new(
                        ErrorKind::InvalidData,
                        format!("cannot parse char '{}'", c)
                    )))
                },
                None => panic!("Char at position {} doesn't exist", self.position)
            }
        }

        Ok(result)
    }

    fn parse_integer(&mut self, chars: &Vec<char>) -> Result<Token, Box<dyn Error>> {
        let mut result = vec![chars.get(self.position).unwrap()];
        self.position += 1;

        while chars.len() > self.position {
            match chars.get(self.position) {
                Some(c) => match c {
                    '0'..'9' => result.push(c),
                    _ => return Ok(Token::Integer(String::from_iter(result).parse()?))
                },
                None => panic!("Char at position {} doesn't exist", self.position)
            }

            self.position += 1;
        }

        Ok(Token::Integer(String::from_iter(result).parse()?))
    }
}