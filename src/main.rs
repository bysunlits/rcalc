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
    Type(Operator),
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

fn main() {
    loop {
        let line = match input() {
            Ok(Some(s)) => s,
            Ok(None) => return,
            Err(_) => panic!("Error input"),
        };
        let parsed_input = iter_str_and_parse(&line);
        if let Ok(tree) = CalculateTree::deserialization(parsed_input) {
            println!("{}", resolve_tree(tree));
        }
    }
}

fn input() -> io::Result<Option<String>> {
    print!("> ");
    io::stdout().flush()?;
    let mut input = String::new();
    if io::stdin().read_line(&mut input)? == 0 {
        return Ok(None);
    }

    let line = input.trim().to_string();
    if line.eq_ignore_ascii_case("exit") {
        return Ok(None);
    }
    Ok(Some(line))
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

fn check_token(token: &str) -> Option<TokenType> {
    match token.chars().next() {
        Some(ch) if check_prefix(ch) => {
            if token
                .chars()
                .nth(1)
                .is_some_and(|b| check_char(b) == Some(CharType::Number))
            {
                Some(TokenType::Number)
            } else {
                Some(TokenType::Type(Operator::Sub))
            }
        }
        Some('0'..='9') => Some(TokenType::Number),
        Some(ch) => match_operator(ch).map(TokenType::Type),
        None => None,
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

impl CalculateTree {
    fn deserialization(token_vec: Vec<String>) -> Result<CalculateTree, &'static str> {
        if let Some(TokenType::Type(oper)) = check_token(&token_vec[1])
            && check_token(&token_vec[0]) == Some(TokenType::Number)
            && check_token(&token_vec[2]) == Some(TokenType::Number)
        {
            let left = Box::new(CalculateTree::Num(token_vec[0].parse::<i32>().unwrap()));
            let right = Box::new(CalculateTree::Num(token_vec[2].parse::<i32>().unwrap()));
            return Ok(Self::Operation {
                op: oper,
                left_node: left,
                right_node: right,
            });
        }
        Err("Failed")
    }
}

fn resolve_tree(tree: CalculateTree) -> i32 {
    match tree {
        CalculateTree::Num(number) => number,
        CalculateTree::Operation {
            op,
            left_node,
            right_node,
        } => calculate(resolve_tree(*left_node), resolve_tree(*right_node), op),
    }
}

fn calculate(int1: i32, int2: i32, oper: Operator) -> i32 {
    match oper {
        Operator::Add => int1 + int2,
        Operator::Mul => int1 * int2,
        Operator::Sub => int1 - int2,
        Operator::Div => int1 / int2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(expr: &str) -> Option<i32> {
        let line = expr.trim();
        let parsed_input = iter_str_and_parse(line);
        let tree = CalculateTree::deserialization(parsed_input);
        tree.ok().map(resolve_tree)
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
