//! Parse and execute commands


use unsvg::Image;

use crate::{turtle::Turtle, unit_type::{MathOperation, UnitType}};

use super::expr::Expr;
pub struct ScriptExecutor<'a>{
    turtle: Turtle,
    functions: Vec<Function<'a>>,
    variables: Vec<Option<UnitType>>,
}


#[derive(Clone)]
struct Function<'a> {
    args: &'a Vec<usize>,
    commands: &'a Vec<Expr>,
}

impl<'a> ScriptExecutor<'a> {
    pub fn new(width: u32, height: u32) -> Self {
        
        Self {
            turtle: Turtle::new(width, height),
            functions: Vec::new(),
            variables: vec![None;2048],
        }
    }

    pub fn execute_ast(&mut self, command: &'a [Expr]) -> Result<(), String> {
        for command in command {
            self.parse_expr(command)?;
        }
        Ok(())
    }

    fn parse_expr(&mut self, command: &'a Expr) -> Result<UnitType, String> {
        match command {
            Expr::Unit(value) => {
                if let UnitType::Variable(var) = value {
                    if *var < 128 {
                        let resolved_value = match var {
                            0 => self.turtle.position.0.round(),
                            1 => self.turtle.position.1.round(),
                            2 => self.turtle.color as f32,
                            3 => self.turtle.heading as f32,
                            _ => panic!("Unknown system variable index: {}", var),
                        };
                        return Ok(UnitType::Constant(resolved_value));
                    } else {
                        return match self.variables.get(var - 128) {
                            Some(&Some(value)) => Ok(value),
                            Some(&None) => Err(format!("Variable at index {} is uninitialized", var - 128)),
                            None => Err(format!("Variable index {} out of bounds", var - 128)),
                        };
                    }
                }
                Ok(*value)
            }
            Expr::Call { address, args } => self.execute_command(address, args),
            Expr::Function {
                address,
                args,
                commands,
            } => {
                if *address - 128 != self.functions.len() {
                    return Err(format!(
                        "Function address mismatch. Expected {}, found {}",
                        self.functions.len() + 128,
                        address
                    ));
                }
                self.functions.push(Function { args, commands });
                Ok(UnitType::Boolean(true))
            }
            Expr::Let { address, value } => {
                if *address - 128 >= self.variables.len() {
                    return Err(format!("Variable address {} out of bounds", address));
                }
                let resolved_value = self.parse_expr(value)?;
                if matches!(resolved_value, UnitType::Variable(_)) {
                    return Err("Attempted to assign a variable to another variable".into());
                }
                self.variables[*address - 128] = Some(resolved_value);
                Ok(UnitType::Boolean(true))
            }
            Expr::AddAssign { address, value } => {
                if *address < 128 || *address - 128 >= self.variables.len() {
                    return Err(format!("Variable address {} not found", address));
                }
                if let UnitType::Constant(addend) = self.parse_expr(value)? {
                    if let Some(UnitType::Constant(existing_value)) = self.variables[*address - 128] {
                        self.variables[*address - 128] = Some(UnitType::Constant(addend + existing_value));
                        return Ok(UnitType::Boolean(true));
                    }
                    return Err(format!("Variable at address {} is not a number", address));
                };
                Err("Attempted to add a non-numeric value".into())
            }
            Expr::Binary { math_op, left, right } => {
                let left_value = self.parse_expr(left)?;
                let right_value = self.parse_expr(right)?;
                let number_op = || {
                    let left_num = match left_value {
                        UnitType::Constant(num) => num,
                        _ => return Err("Left operand must be a number".to_string()),
                    };
                    let right_num = match right_value {
                        UnitType::Constant(num) => num,
                        _ => return Err("Right operand must be a number".into()),
                    };
                    Ok((left_num, right_num))
                };
                let bool_op = || {
                    let left_bool = match left_value {
                        UnitType::Boolean(val) => val,
                        _ => return Err("Left operand must be a boolean".to_string()),
                    };
                    let right_bool = match right_value {
                        UnitType::Boolean(val) => val,
                        _ => return Err("Right operand must be a boolean".into()),
                    };
                    Ok((left_bool, right_bool))
                };
                match math_op {
                    MathOperation::Add => {
                        let (left, right) = number_op()?;
                        Ok(UnitType::Constant(left + right))
                    }
                    MathOperation::Sub => {
                        let (left, right) = number_op()?;
                        Ok(UnitType::Constant(left - right))
                    }
                    MathOperation::Mul => {
                        let (left, right) = number_op()?;
                        Ok(UnitType::Constant(left * right))
                    }
                    MathOperation::Div => {
                        let (left, right) = number_op()?;
                        if right.abs() < 0.001 {
                            return Err("Attempted to divide by zero".into());
                        }
                        Ok(UnitType::Constant(left / right))
                    }
                    MathOperation::Eq => Ok(UnitType::Boolean(left_value == right_value)),
                    MathOperation::Ne => Ok(UnitType::Boolean(left_value != right_value)),
                    MathOperation::Gt => {
                        let (left, right) = number_op()?;
                        Ok(UnitType::Boolean(left > right))
                    }
                    MathOperation::Lt => {
                        let (left, right) = number_op()?;
                        Ok(UnitType::Boolean(left < right))
                    }
                    MathOperation::And => {
                        let (left, right) = bool_op()?;
                        Ok(UnitType::Boolean(left && right))
                    }
                    MathOperation::Or => {
                        let (left, right) = bool_op()?;
                        Ok(UnitType::Boolean(left || right))
                    }
                }
            }
            Expr::If { condition, command } => {
                let condition_value = self.parse_expr(condition)?;
                if let UnitType::Boolean(true) = condition_value {
                    for cmd in command {
                        self.parse_expr(cmd)?;
                    }
                }
                Ok(UnitType::Boolean(true))
            }
            Expr::While { condition, command } => {
                while let UnitType::Boolean(true) = self.parse_expr(condition)? {
                    for cmd in command {
                        self.parse_expr(cmd)?;
                    }
                }
                Ok(UnitType::Boolean(true))
            }
            _ => Ok(UnitType::Boolean(true)),
        }
    }
    
    fn execute_command(&mut self, address: &usize, args: &'a [Expr]) -> Result<UnitType, String> {
        // check if the number of arguments is correct
        fn check_args_len(args: &[Expr], expected: usize, func_name: &str) -> Result<(), String> {
            if args.len() != expected {
                Err(format!("{} requires {} argument(s)", func_name, expected))
            } else {
                Ok(())
            }
        }
    
        if address < &128 {
            match address {
                0 => {
                    check_args_len(args, 1, "FORWARD")?;
                    let distance: f32 = self.parse_expr(&args[0])?.try_into()?;
                    self.turtle.move_pen(0, distance)?;
                    Ok(UnitType::Boolean(true))
                }
                1 => {
                    check_args_len(args, 1, "BACK")?;
                    let distance: f32 = self.parse_expr(&args[0])?.try_into()?;
                    self.turtle.move_pen(2, distance)?;
                    Ok(UnitType::Boolean(true))
                }
                2 => {
                    check_args_len(args, 1, "LEFT")?;
                    let angle: f32 = self.parse_expr(&args[0])?.try_into()?;
                    self.turtle.move_pen(3, angle)?;
                    Ok(UnitType::Boolean(true))
                }
                3 => {
                    check_args_len(args, 1, "RIGHT")?;
                    let angle: f32 = self.parse_expr(&args[0])?.try_into()?;
                    self.turtle.move_pen(1, angle)?;
                    Ok(UnitType::Boolean(true))
                }
                4 => {
                    check_args_len(args, 1, "SETX")?;
                    let x: f32 = self.parse_expr(&args[0])?.try_into()?;
                    self.turtle.position.0 = x;
                    Ok(UnitType::Boolean(true))
                }
                5 => {
                    check_args_len(args, 1, "SETY")?;
                    let y: f32 = self.parse_expr(&args[0])?.try_into()?;
                    self.turtle.position.1 = y;
                    Ok(UnitType::Boolean(true))
                }
                6 => {
                    check_args_len(args, 0, "PENUP")?;
                    self.turtle.is_pen_down = false;
                    Ok(UnitType::Boolean(true))
                }
                7 => {
                    check_args_len(args, 0, "PENDOWN")?;
                    self.turtle.is_pen_down = true;
                    Ok(UnitType::Boolean(true))
                }
                8 => {
                    check_args_len(args, 1, "SETPENCOLOR")?;
                    let color: f32 = self.parse_expr(&args[0])?.try_into()?;
                    self.turtle.color = color as usize;
                    Ok(UnitType::Boolean(true))
                }
                9 => {
                    check_args_len(args, 1, "SETHEADING")?;
                    let heading: f32 = self.parse_expr(&args[0])?.try_into()?;
                    self.turtle.heading = heading as i32;
                    Ok(UnitType::Boolean(true))
                }
                10 => {
                    check_args_len(args, 1, "TURN")?;
                    let angle: f32 = self.parse_expr(&args[0])?.try_into()?;
                    self.turtle.heading += angle as i32;
                    Ok(UnitType::Boolean(true))
                }
                _ => Err("Unknown system command".into()),
            }
        } else {
            let func_idx = address - 128;
            if func_idx >= self.functions.len() {
                return Err("Custom function not found".into());
            }
            
            if self.functions[func_idx].args.len() != args.len() {
                return Err("Incorrect number of arguments for custom function".into());
            }
            
            for (arg_idx, arg) in args.iter().enumerate() {
                let parsed_arg = self.parse_expr(arg)?;
                self.variables[self.functions[func_idx].args[arg_idx] - 128] = Some(parsed_arg);
            }
            
            for command in self.functions[func_idx].commands {
                self.parse_expr(command)?;
            }
            Ok(UnitType::Boolean(true))
        }
    }
    

    pub fn finalize_image(self)->Image{
        self.turtle.image
    }
}
