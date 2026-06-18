//! 在这个文件中定义了单元类型

/// 单元类型
#[derive(Clone, Copy,Debug)]
pub enum UnitType{
    Boolean(bool),
    Constant(f32),
    /// address
    /// 0-3 is xcor,ycor,heading,color
    Variable(usize),
}

impl TryFrom<UnitType> for f32 {
    type Error = &'static str;

    fn try_from(value: UnitType) -> Result<Self, Self::Error> {
        match value {
            UnitType::Constant(c) => Ok(c),
            _ => Err("Not a constant"),
        }
    }
}

impl PartialEq for UnitType {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (UnitType::Boolean(a), UnitType::Boolean(b)) => a == b,
            (UnitType::Constant(a), UnitType::Constant(b)) => (a-b).abs()<0.1,
            (UnitType::Variable(a), UnitType::Variable(b)) => a == b,
            _ => false,
        }
    }
}
impl Eq for UnitType{}
// 操作符号
#[derive(Clone, Copy,PartialEq, Eq,Debug)]
pub enum MathOperation {
    Add,
    Sub,
    Mul,
    Div,
    And,
    Or,
    Eq,
    Ne,
    Gt,
    Lt,
}