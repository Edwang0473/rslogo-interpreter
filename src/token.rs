use std::{collections::HashMap, sync::OnceLock};

static mut TOKEN_PARSER: OnceLock<TokenState> = OnceLock::new();

use logos::Logos;
use crate::unit_type::*;

#[derive(Logos,Clone,PartialEq, Eq,Debug)]
#[logos(error = &'static str)]
pub enum Token {
    #[regex("//[^\n]*|\t| +", logos::skip)]
    Skip,
    #[regex(r#"\n"#)]
    Enter,
    #[token("END")]
    End,
    #[token("IF")]
    If,
    #[token("WHILE")]
    While,
    #[token("MAKE")]
    Make,
    #[token("TO")]
    To,
    #[token("ADDASSIGN")]
    AddAssign,
    #[token("[")]
    LeftBracket,
    #[token("]")]
    RightBracket,

    #[token("EQ", |_|MathOperation::Eq)]
    #[token("NE", |_|MathOperation::Ne)]
    #[token("GT", |_|MathOperation::Gt)]
    #[token("LT", |_|MathOperation::Lt)]
    #[token("AND", |_|MathOperation::And)]
    #[token("OR", |_|MathOperation::Or)]
    #[token("+", |_|MathOperation::Add)]
    #[token("-", |_|MathOperation::Sub)]
    #[token("*", |_|MathOperation::Mul)]
    #[token("/", |_|MathOperation::Div)]
    MathOperation(MathOperation),

    #[token("XCOR", |_| UnitType::Variable(0))]
    #[token("YCOR", |_| UnitType::Variable(1))]
    #[token("COLOR", |_| UnitType::Variable(2))]
    #[token("HEADING", |_| UnitType::Variable(3))]
    #[token("\"TRUE", |_| UnitType::Boolean(true))]
    #[token("\"FALSE", |_| UnitType::Boolean(false))]
    #[regex(r#""[\-]?[0-9]+\.?[0-9]*"#, |lex| {
        let slice = lex.slice();
        let constant_str = &slice[1..];
        UnitType::Constant(constant_str.parse::<f32>().unwrap())
    })]
    #[regex(r#":[a-zA-Z_]+[a-zA-Z0-9_]*"#, |lex|{
        let var=TokenState::get_instance().get_variable(&lex.slice()[1..]);
        var.map(UnitType::Variable)
        
    })]
    Unit(UnitType),

    #[regex(r#""[a-zA-Z_]+[a-zA-Z0-9_]*"#, |lex|{
        TokenState::get_instance().get_mark_variable(&lex.slice()[1..])
    })]
    MarkVariable(usize),

    /// address
    /// 0-10 is Forward,Back,Left,Right,SetX,SetY,
    /// PenUp,PenDown,SetPenColor,SetHeading,TURN
    #[token("FORWARD", |_| 0)]
    #[token("BACK", |_| 1)]
    #[token("LEFT", |_| 2)]
    #[token("RIGHT", |_| 3)]
    #[token("SETX", |_| 4)]
    #[token("SETY", |_| 5)]
    #[token("PENUP", |_| 6)]
    #[token("PENDOWN", |_| 7)]
    #[token("SETPENCOLOR", |_| 8)]
    #[token("SETHEADING", |_| 9)]
    #[token("TURN", |_| 10)]
    #[regex(r#"[a-zA-Z_]+[a-zA-Z0-9_]*"#, |lex|{
        TokenState::get_instance().get_function(lex.slice())
    })]
    CustomFunction(usize),

    Error,
}



pub struct TokenState{
    // Record variables
    variable:HashMap<String,usize>,
    variable_index:usize,
    // Record Functions
    function:HashMap<String,usize>,
    function_index:usize,
}

impl TokenState{
    pub fn get_instance()->&'static mut TokenState{
        
        unsafe{
            TOKEN_PARSER.get_or_init(TokenState::new);
            TOKEN_PARSER.get_mut().unwrap()
        }
    }
    pub fn reset(&mut self){
        self.variable.clear();
        self.variable_index=128;
        self.function.clear();
        self.function_index=128;
    }
    fn new()->Self{
        TokenState{
            variable:HashMap::new(),
            variable_index:128,
            function:HashMap::new(),
            function_index:128,
        }
    }
    pub fn get_variable(&mut self,name:&str)->Result<usize,&'static str>{
        self.variable.get(name).copied().ok_or("Variable not found")
    }
    pub fn get_function(&mut self,name:&str)->usize{
        *self.function.entry(name.to_owned()).or_insert_with(||{
            let index=self.function_index;
            self.function_index+=1;
            index
        })
    }
    pub fn get_mark_variable(&mut self,name:&str)->usize{
        *self.variable.entry(name.to_owned()).or_insert_with(||{
            let index=self.variable_index;
            self.variable_index+=1;
            index
        })
    }
}

#[cfg(test)]
mod tests{
    use logos::Logos;

    #[test]
    fn simple_test() {
        // set input string
        let input = include_str!("../logo_examples/3_05_spiral.lg");

        // create lexer and collect all tokens
        let tokens = super::Token::lexer(input).spanned().collect::<Vec<_>>();
        println!("{:?}", tokens);
    }
}