use std::collections::HashMap;
use std::io::{self, Write};


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharType {
    Number,
    Type(Operator),
    Space,
}

#[derive(PartialEq, Eq)]
pub enum TokenType {
    Number,
    Variable,
    Type(Operator),
    Unknow,
}

#[derive(Eq, PartialEq, Clone, Copy, Debug)]
pub enum Operator {
    Mul,
    Add,
    Sub,
    Div,
}

enum CalculateTree {
    Num(i32),
    Operation {
        op: Operator,
        left_node: Box<CalculateTree>,
        right_node: Box<CalculateTree>,
    },
}

enum InputError {
    Empty,
    Exit,
    FlushError,
    ReadError,
}

fn main() {
    let mut map:HashMap<String,i32>=HashMap::new();
    ctrlc::set_handler(||{
        print!("\nForcely exited.\n");
        let _ = io::stdout().flush();
        std::process::exit(0);
    }).expect("CTRL+C exit failed.");
    loop {
        let line = match input() {
            Ok(s) => s,
            Err(InputError::Empty) => continue,
            Err(InputError::Exit) => {print!("ERR:Exited.");return},
            Err(InputError::FlushError) => panic!("ERR:Flush error"),
            Err(InputError::ReadError) => panic!("ERR:Read error"),
        };
        let parsed_input = iter_str_and_parse(&line);
        match CalculateTree::deserialization(parsed_input, &mut map) {
            Ok(tree) => match resolve_tree(tree) {
                Ok(ans) => println!("{ans}"),
                Err(err) => eprintln!("ERR:{err}"),
            },
            Err(e) if e=="Definition declaration"=> {
                continue;
            }
            Err(other) => {
                print!("{}",other)
            }
        }

    }
}

fn input() -> Result<String,InputError> {
    print!("> ");
    io::stdout().flush().map_err(|_e|InputError::FlushError)?;
    let mut input = String::new();
    if io::stdin()
        .read_line(&mut input)
        .map_err(|_| InputError::ReadError)?
        == 0
    {
        return Err(InputError::Exit);
    }

    let line = input.trim().to_string();
    if line.eq_ignore_ascii_case("exit") {
        return Err(InputError::Exit);
    }else if line.is_empty() {
        return Err(InputError::Empty);
    }
    Ok(line)
}

fn check_prefix(ch: char) -> bool {
    matches!(ch, '-')
}

fn check_char(ch: char) -> Option<CharType> {
    match ch {
        '0'..='9' => Some(CharType::Number),
        ' ' => Some(CharType::Space),
        ch => match_operator(ch).map(CharType::Type),
    }
}

fn check_token(token: &str) -> TokenType {
    match token.chars().next() {
        Some(ch) if check_prefix(ch) => {
            if token
                .chars()
                .nth(1)
                .is_some_and(|b| check_char(b) == Some(CharType::Number))
            {
                TokenType::Number
            } else {
                TokenType::Type(Operator::Sub)
            }
        }
        Some('0'..='9') => TokenType::Number,
        Some(ch) => match ch{
            oper  if match_operator(oper).is_some()=>
                TokenType::Type(match_operator(ch).unwrap()),
            _declaration =>
                TokenType::Variable
        },
        _ => TokenType::Unknow
    }
}

fn match_operator(be_matched: char) -> Option<Operator> {
    match be_matched {
        '*' => Some(Operator::Mul),
        '/' => Some(Operator::Div),
        '-' => Some(Operator::Sub),
        '+' => Some(Operator::Add),
        _ => None,
    }
}

fn iter_str_and_parse(raw_str: &str) -> Vec<String> {
    raw_str.split_whitespace().map(String::from).collect()
}

fn variable_to_number(var:&String,map:&HashMap<String,i32>)->Option<i32>{
    map.get(var).map(|i|*i)
}

impl CalculateTree {
    fn deserialization(token_vec: Vec<String>,map:&mut HashMap<String,i32> ) -> Result<CalculateTree, &'static str> {
        if token_vec.len()<3{
            return Err("Wrong input")
        }

        match token_vec.clone() {
            _ 
                if let TokenType::Type(oper) = check_token(&token_vec[1])=>{
                    let left_number=match check_token(&*token_vec[0]){
                        TokenType::Number=>token_vec[0].parse::<i32>().unwrap(),
                        TokenType::Variable=>variable_to_number(&token_vec[0],map).expect(&format!("Can't find this variable:{}",token_vec[0])),
                        _ =>Err(&format!("Unknow input{}",token_vec[0])).unwrap(),
                    };
                    let right_number=match check_token(&*token_vec[2]){
                        TokenType::Number=>token_vec[2].parse::<i32>().unwrap(),
                        TokenType::Variable=>variable_to_number(&token_vec[2],map).expect(&format!("Can't find this variable:{}",token_vec[2])),
                        _ =>Err(&format!("Unknow input{}",token_vec[2])).unwrap(),
                    };
                    let left = Box::new(CalculateTree::Num(left_number));
                    let right = Box::new(CalculateTree::Num(right_number));
                    return Ok(Self::Operation {
                        op: oper,
                        left_node: left,
                        right_node: right,
                    });
                }
            definition 
                if definition[0].eq_ignore_ascii_case("let")
                &&definition[2].eq_ignore_ascii_case("=")=>{
                    map.insert(definition[1].clone(), definition[4].parse::<i32>().expect("Parse error"));
                    Err("Definition declaration")
                }
            _ =>Err("Invalid Operation!")

        }
    }
}

fn resolve_tree(tree: CalculateTree) -> Result<i32,&'static str> {
    match tree {
        CalculateTree::Num(number) => Ok(number),
        CalculateTree::Operation {
            op,
            left_node,
            right_node,
        } => Ok(calculate(
            resolve_tree(*left_node)?, 
            resolve_tree(*right_node)?, 
            op))?,
    }
}

fn calculate(int1: i32, int2: i32, oper: Operator) -> Result<i32,&'static str> {
    match oper {
        Operator::Add => int1.checked_add(int2).ok_or("Addition Overflow!"),
        Operator::Mul => int1.checked_mul(int2).ok_or("Multiplication Overflow!"),
        Operator::Sub => int1.checked_sub(int2).ok_or("Substration Overflow!"),
        Operator::Div => int1.checked_div(int2).ok_or("Can't Be Devided 0!")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(expr: &str) -> Option<i32> {
        let map=&mut HashMap::new();
        let line = expr.trim();
        let parsed_input = iter_str_and_parse(line);
        let tree = CalculateTree::deserialization(parsed_input,map);
        tree.and_then(resolve_tree).ok()
    }

    // --- 基础四则运算 ---
    #[test]
    fn test_add_positive() {
        assert_eq!(eval("12 + 34"), Some(46));
    }

    #[test]
    fn test_add_with_zero() {
        assert_eq!(eval("0 + 7"), Some(7));
    }

    #[test]
    fn test_subtract_positive_result() {
        assert_eq!(eval("9 - 4"), Some(5));
    }

    #[test]
    fn test_subtract_negative_result() {
        assert_eq!(eval("10 - 25"), Some(-15));
    }

    #[test]
    fn test_subtract_to_zero() {
        assert_eq!(eval("10 - 10"), Some(0));
    }

    #[test]
    fn test_multiply_positive() {
        assert_eq!(eval("6 * 7"), Some(42));
    }

    #[test]
    fn test_multiply_by_zero() {
        assert_eq!(eval("0 * 99999"), Some(0));
    }

    #[test]
    fn test_divide_exact() {
        assert_eq!(eval("8 / 2"), Some(4));
    }

    // --- 负数与向零截断除法 ---
    #[test]
    fn test_add_negative_operands() {
        assert_eq!(eval("-15 + -25"), Some(-40));
    }

    #[test]
    fn test_multiply_negative_operands() {
        assert_eq!(eval("-5 * -3"), Some(15));
    }

    #[test]
    fn test_divide_positive_truncates_toward_zero() {
        assert_eq!(eval("9 / 2"), Some(4));
    }

    #[test]
    fn test_divide_negative_truncates_toward_zero() {
        assert_eq!(eval("-9 / 2"), Some(-4));
    }

    // --- 空白字符处理 ---
    #[test]
    fn test_leading_and_trailing_spaces() {
        assert_eq!(eval("  5 * 3  "), Some(15));
    }

    #[test]
    fn test_multiple_spaces_between_tokens() {
        assert_eq!(eval("   42   -   12   "), Some(30));
    }

    // --- i32 极值边界 ---
    #[test]
    fn test_i32_max_boundary() {
        assert_eq!(eval("2147483646 + 1"), Some(i32::MAX));
    }

    #[test]
    fn test_i32_min_boundary() {
        assert_eq!(eval("-2147483647 - 1"), Some(i32::MIN));
    }
}
 