//! Tiny SSA-like IR: constants and binary operations over constants or values.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operand {
    Const(i64),
    Var(String),
}

impl fmt::Display for Operand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Operand::Const(value) => write!(f, "{}", value),
            Operand::Var(name) => f.write_str(name),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
}

impl BinOp {
    pub fn parse(word: &str) -> Option<Self> {
        Some(match word {
            "add" => BinOp::Add,
            "sub" => BinOp::Sub,
            "mul" => BinOp::Mul,
            "div" => BinOp::Div,
            _ => return None,
        })
    }

    pub fn eval(self, lhs: i64, rhs: i64) -> Option<i64> {
        match self {
            BinOp::Add => lhs.checked_add(rhs),
            BinOp::Sub => lhs.checked_sub(rhs),
            BinOp::Mul => lhs.checked_mul(rhs),
            BinOp::Div if rhs == 0 => None,
            BinOp::Div => lhs.checked_div(rhs),
        }
    }
}

impl fmt::Display for BinOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            BinOp::Add => "add",
            BinOp::Sub => "sub",
            BinOp::Mul => "mul",
            BinOp::Div => "div",
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Inst {
    Const {
        dst: String,
        value: i64,
    },
    Bin {
        dst: String,
        op: BinOp,
        lhs: Operand,
        rhs: Operand,
    },
}

impl fmt::Display for Inst {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Inst::Const { dst, value } => write!(f, "{} = const {}", dst, value),
            Inst::Bin {
                dst,
                op,
                lhs,
                rhs,
            } => write!(f, "{} = {} {} {}", dst, op, lhs, rhs),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Module {
    pub insts: Vec<Inst>,
}

impl Module {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut insts = Vec::new();
        for (idx, raw) in text.lines().enumerate() {
            let lineno = idx + 1;
            let line = raw.split(';').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let (dst, rhs) = line
                .split_once('=')
                .ok_or_else(|| format!("line {}: expected `name = ...`", lineno))?;
            let dst = dst.trim();
            if dst.is_empty() {
                return Err(format!("line {}: missing destination name", lineno));
            }
            let parts: Vec<&str> = rhs.split_whitespace().collect();
            let inst = match parts.as_slice() {
                ["const", value] => Inst::Const {
                    dst: dst.to_string(),
                    value: value
                        .parse()
                        .map_err(|_| format!("line {}: invalid integer `{}`", lineno, value))?,
                },
                [op, lhs, rhs] => Inst::Bin {
                    dst: dst.to_string(),
                    op: BinOp::parse(op)
                        .ok_or_else(|| format!("line {}: unknown op `{}`", lineno, op))?,
                    lhs: parse_operand(lhs, lineno)?,
                    rhs: parse_operand(rhs, lineno)?,
                },
                _ => {
                    return Err(format!(
                        "line {}: expected `const N` or `op lhs rhs`",
                        lineno
                    ))
                }
            };
            insts.push(inst);
        }
        Ok(Module { insts })
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        for inst in &self.insts {
            out.push_str(&inst.to_string());
            out.push('\n');
        }
        out
    }
}

fn parse_operand(token: &str, lineno: usize) -> Result<Operand, String> {
    if let Ok(value) = token.parse::<i64>() {
        return Ok(Operand::Const(value));
    }
    if token.is_empty() {
        return Err(format!("line {}: empty operand", lineno));
    }
    Ok(Operand::Var(token.to_string()))
}
