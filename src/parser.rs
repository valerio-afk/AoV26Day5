use logos::{Logos,Lexer};

fn skip_brackets(lex: &mut Lexer<Token>,exclude:Option<&str>) -> Option<u8>
{
    let slice = lex.slice();


    let mut value = slice[1..slice.len() - 1].to_string();

    if let Some(exclude_char) = exclude
    {
        value = value
            .chars()
            .filter(|c| !exclude_char.contains(*c))
            .collect::<String>();
    }

    Some(value.parse::<u8>().unwrap())
}

fn replace_action(lex: &mut Lexer<Token>) -> Option<(u8,u8)>
{
    let slice = lex.slice();
    let raw_values = (&slice[1..slice.len() - 1])
        .split("->")
        .map(|x| x.parse::<u8>().unwrap())
        .collect::<Vec<u8>>();

    Some((raw_values[0],raw_values[1]))
}
#[derive(Logos, Debug, PartialEq)]
#[logos(skip r" ")]
pub enum Token
{
    #[regex(r"\[[0-9]\]", |l| skip_brackets(l,None))]
    Number(u8),
    #[regex(r"\[\*[0-9]\]", |l| skip_brackets(l,Some("*")))]
    Mul(u8),
    #[regex(r"\[\/[0-9]\]", |l| skip_brackets(l,Some("/")))]
    Div(u8),
    #[regex(r"\[[0-9]->[0-9]\]",replace_action)]
    Replace((u8, u8)),

    #[token("[oct]")]
    Oct,
    #[token("[bksp]")]
    Bksp,
}

impl Token
{
    pub fn press(&self,current_value:u128, display_limit:bool) -> u128
    {
        let mut new_value = {
            match self
            {
                Token::Number(n) => current_value * 10 + (*n as u128),
                Token::Mul(n) => current_value * (*n as u128),
                Token::Div(n) => current_value / (*n as u128),
                Token::Replace((a, b)) =>
                    {
                        current_value
                            .to_string()
                            .replace(a.to_string().as_str(), b.to_string().as_str())
                            .parse()
                            .unwrap()
                    }
                Token::Oct => {
                    format!("{:o}", current_value).parse().unwrap()
                }
                Token::Bksp => current_value / 10
            }
        };

        if display_limit
        {
            if new_value > 9999
            {
                new_value = current_value;
            }
        }
        
        new_value
    }

    pub fn parse_sequence(tokens:&[&Token],display_limit:bool) -> u128
    {
        let mut current_value:u128 = 0;

        for t in tokens.iter()
        {
            current_value = t.press(current_value, display_limit);
        }

        current_value
    }
}

