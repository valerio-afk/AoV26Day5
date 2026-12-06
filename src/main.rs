mod parser;
pub mod algo;

use std::fmt;
use parser::Token;
use logos::Logos;
use std::fmt::Display;
use std::error::Error;
use std::process::exit;
use crate::algo::{find_combinations, state_machine};

#[derive(Debug)]
enum ProgramError<>
{
    LexError(String,usize)
}

impl Display for ProgramError
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
    {
        match self
        {
            ProgramError::LexError(tok, pos) => write!(f, "Invalid token {} at {}",tok, pos),
        }
    }
}

impl Error for ProgramError {}

fn main()
{
    if let Err(e) = run()
    {
        eprintln!("Error: {}", e);
        exit(1);
    }
}

fn run() -> Result<(), ProgramError>
{
    let mut lex = Token::lexer("[9] [0->2] [1->9] [*7] [bksp] [/2] [*8] [4] [oct]");
    let mut tokens = Vec::new();

    while let Some(t) = lex.next()
    {
        match t
        {
            Ok(tok) => tokens.push(tok),
            Err(_) =>
            {
                //eprintln!("Invalid token {} at {}",lex.slice(), lex.span().start);
                return Err(ProgramError::LexError(lex.slice().to_string(),lex.span().start));
            }
        }
    }

    let results1 = find_combinations(&tokens,3);
    let results2 = state_machine(&tokens);


    println!("Solution 1: {:?}", results1.iter().map(|r|r.value).sum::<u128>());
    println!("Solution 2: {:?}", results2
        .iter()
        .enumerate()
        .map(|(idx,visited)| (if *visited {idx} else {0}) as u128).sum::<u128>());


    Ok(())
}
