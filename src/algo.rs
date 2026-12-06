use crate::parser::Token;

#[derive(Debug)]
pub struct SearchResult<'a>
{
    pub sequence:Vec<&'a Token>,
    pub value:u128,
}

fn recursive_search<'a> (
    results:&mut Vec<SearchResult<'a>>,
    stack:&mut Vec<&'a Token>,
    tokens:&'a[Token],
    limit:usize
)
{

    if stack.len()>0
    {
        let current_value : u128 = Token::parse_sequence(stack,false);
        let previous_value: u128 = Token::parse_sequence(&stack[..stack.len()-1],false);

        if (current_value!=previous_value) && (current_value!=0)
        {
            if results.iter().filter(|r| r.value==current_value).count() == 0
            {
                results.push(
                    SearchResult {
                        sequence: stack.clone(),
                        value: current_value
                    }
                );
            }
        }
        else
        {
            return;
        }
    }


    if limit > 0
    {
        for token in tokens
        {
            stack.push(token);
            recursive_search(results, stack, tokens, limit - 1);
            stack.pop();
        }
    }
}


pub fn find_combinations<'a>(tokens:&'a Vec<Token>, limit:usize) -> Vec<SearchResult<'a>>
{
    let mut stack:Vec<&Token> = Vec::new();
    let mut results:Vec<SearchResult<'a>> = Vec::new();

    recursive_search(&mut results, &mut stack, &tokens, limit);

    results.sort_by(|a,b| a.value.cmp(&b.value));
    results
}

pub fn explore_graph<'a>(states:&mut[bool;10000],tokens:&'a Vec<Token>,location:usize)
{
    states[location] = true;

    for t in tokens.iter()
    {
        let new_location:usize = t.press(location as u128, true) as usize;

        if states[new_location] == false
        {
            explore_graph(states,tokens,new_location);
        }
    }
}

pub fn state_machine<'a>(tokens:&'a Vec<Token>) -> Vec<bool>
{
    let mut states:[bool;10000] = [false;10000];

    explore_graph(&mut states,tokens,0);


    states.to_vec()
}