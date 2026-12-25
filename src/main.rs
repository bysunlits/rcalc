use std::{fmt::Error, io};
use std::cmp::PartialEq;
use std::iter::zip;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharType{
    NUMBER,
    Type(Operator),
    SPACE,
}
#[derive(PartialEq,Eq)]
pub enum TokenType{
    NUMBER,
    Type(Operator),
}
#[derive(Eq, PartialEq, Clone, Copy, Debug)]
pub enum Operator{
    MULTIPLY,
    ADD,
    REDUCE,
    DIVIDE,
}

struct CaculateTree{
    node1:Box<Option<CaculateTree>>,
    node2:Box<Option<CaculateTree>>,
    operator:Option<Operator>,
    int:Option<i32>,
}

fn main() {
    loop{
        let line=input();
        let parsed_input;
        match line {
            Ok(s)=>{
                println!("{:?}", s);
                parsed_input=iter_str_and_parse(&s.clone());
            },
            Err(e)=>panic!("Error input"),
        }
        let tree=CaculateTree::deserialization(parsed_input);
        let answer=resoleve_tree(tree);
        if let Some(ans)=answer{
            println!("> Answer:{}\n",ans);
        }
        //TODO:CTRL+C/D优雅退出
    }
}
fn input()->io::Result<String>{
    println!(">");
    let mut input=String::new();
    io::stdin().read_line(&mut input)?;

    let line=input.trim().to_string();
    Ok(line)
}

fn check_char(ch:char)->Option<CharType> {
    const VALID_OPERS: [char; 4] = ['*', '/', '+', '-'];

    match ch {
        ch if '0'<=ch&&ch<='9'=>{
            Some(CharType::NUMBER)
        }
        ' ' => Some(CharType::SPACE),
        ch =>{
            if let Some(t)=match_operator(ch){
                Some(CharType::Type(t))
            }else {
                None
            }
        }
    }
}
fn check_token(ch:&String)->Option<TokenType>{
    const VALID_OPERS:[char;4]=['*','/','+','-'];
    let operator_type:Operator;
    match ch.chars().next(){
        Some(ch) if '0'<=ch&&ch<='9'=>{
            Some(TokenType::NUMBER)
        }
        Some(ch) =>{
            if let Some(t)=match_operator(ch){
                Some(TokenType::Type(t))
            }else {
                None
            }
        }
        _ => None
    }
}

fn match_operator(be_matched:char)->Option<Operator>{
    match be_matched {
        '*'=>Some(Operator::MULTIPLY),
        '/'=>Some(Operator::DIVIDE),
        '-'=>Some(Operator::REDUCE),
        '+'=>Some(Operator::ADD),
        _=>None,
    }
}

fn iter_str_and_parse(raw_str:&String) ->Vec<String>{
    let type_vec:Vec<Option<CharType>>=raw_str
    .chars()
    .map(|c|check_char(c))
    .collect();

    let mut last_char:
        (Option<CharType>,char)=(None,'\0');
    let mut token:String=String::new();
    let mut token_vec:Vec<String>=Vec::new();
    let mut idx:usize=0;
    for (slice_type,ch) in zip(type_vec,raw_str.chars()) {
        let slice: Option<CharType> = slice_type;

        if slice_type.is_none()||slice_type.unwrap()==CharType::SPACE {
            if idx+1==raw_str.len(){
                token_vec.push(std::mem::take(&mut token));//这里std::mem::take做的事情是把原本token的String给拿走然后换成默认空值
            }
            idx += 1;
            continue
        }
        else if last_char.0.is_none() {
            last_char = (slice, ch);
            token.push(ch);
            idx+=1;
            continue
        }

        if let (Some(last_c_type),Some(now_c_type))=(last_char.0,slice_type){
            if last_c_type==now_c_type{
                token.push(ch);
            }else {
                token_vec.push(std::mem::take(&mut token));
                token.push(ch);
            }
            if idx+1==raw_str.len(){
                token_vec.push(std::mem::take(&mut token));
            }
            last_char=(Some(now_c_type),ch);
        }else {
            panic!();
        }
        idx+=1;
    }
    token_vec
}

impl CaculateTree{
    fn new(int:Option<i32>,operator:Option<char>)->CaculateTree<>{
        match (int,operator) {
            (Some(i),Some(o))=>CaculateTree{
                node1:Box::new(None),
                node2:Box::new(None),
                int:Some(i),
                operator:Some(match_operator(o).unwrap()),
            },
            (Some(i),None)=>CaculateTree{
                node2:Box::new(None),
                node1:Box::new(None),
                int:Some(i),
                operator:None,
            },
            (None,Some(o))=>CaculateTree{
                node1:Box::new(None),
                node2:Box::new(None),
                int:None,
                operator:Some(match_operator(o).unwrap()),
            },
            _=>CaculateTree{
                node1:Box::new(None),
                node2:Box::new(None),
                operator:None,
                int:None,
            }
        }

    }
    fn deserialization(token_vec:Vec<String>)->Option<CaculateTree<>>{
        let mut tree=CaculateTree::new(None,None);
        if check_token(&token_vec[0])==Some(TokenType::NUMBER)&&check_token(&token_vec[2])==Some(TokenType::NUMBER){
            tree.node1=Box::new(Some(CaculateTree::new(Some(token_vec[0].parse::<i32>().unwrap()),None)));
            println!("{}.{}",token_vec[0].parse::<i32>().unwrap(),token_vec[2].parse::<i32>().unwrap());
            tree.node2=Box::new(Some(CaculateTree::new(Some(token_vec[2].parse::<i32>().unwrap()),None)));
        }
        if let Some(TokenType::Type(t))=check_token(&token_vec[1]){
            let t=check_token(&token_vec[1].clone()).expect("Expect check_token not to return None");
            if let TokenType::Type(oper)=t{
                tree.operator=Some(oper);
            }
            Some(tree)
        }else {
            None
        }
    }
}
fn resoleve_tree(tree:Option<CaculateTree>)->Option<i32>{
    match tree {
       Some(tr)=> {
           match (*tr.node1,*tr.node2) {
               (None,None) => tr.int,
               (None,Some(sub_tr)) => Some(calculate(tr.int.unwrap(), resoleve_tree(Some(sub_tr))?, tr.operator?)),
               (Some(sub_tr),None)=>Some(calculate(resoleve_tree(Some(sub_tr))?,tr.int.unwrap(),  tr.operator?)),
               (Some(sub_tr1),Some(sub_tr2))=>Some(calculate(resoleve_tree(Some(sub_tr1))?,resoleve_tree(Some(sub_tr2))?,  tr.operator?)),
           }
       }
        _=>None
    }


}
fn calculate(int1:i32,int2:i32,oper:Operator)->i32{
    match oper {
        Operator::ADD=>int1+int2,
        Operator::MULTIPLY=>int1*int2,
        Operator::REDUCE=>int1-int2,
        Operator::DIVIDE=>int1/int2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(expr: &str) -> Option<i32> {
        let line = expr.trim().to_string();
        let parsed_input = iter_str_and_parse(&line);
        let tree = CaculateTree::deserialization(parsed_input);
        resoleve_tree(tree)
    }

    #[test]
    fn test_multiply() {
        assert_eq!(eval("5 *3"), Some(15));
        assert_eq!(eval("5*3"), Some(15));
        assert_eq!(eval("5 * 3"), Some(15));
        assert_eq!(eval("12 * 10"), Some(120));
    }

    #[test]
    fn test_add() {
        assert_eq!(eval("1 + 2"), Some(3));
        assert_eq!(eval("10+25"), Some(35));
        assert_eq!(eval("0 +7"), Some(7));
    }

    #[test]
    fn test_subtract() {
        assert_eq!(eval("9 - 4"), Some(5));
        assert_eq!(eval("5-12"), Some(-7));
        assert_eq!(eval("10 -10"), Some(0));
    }

    #[test]
    fn test_divide() {
        assert_eq!(eval("8 / 2"), Some(4));
        assert_eq!(eval("9/2"), Some(4));
        assert_eq!(eval("100 /5"), Some(20));
    }

    #[test]
    fn test_extra_spaces() {
        assert_eq!(eval("  5   *  3  "), Some(15));
        assert_eq!(eval(" 20  +   4 "), Some(24));
    }
}

