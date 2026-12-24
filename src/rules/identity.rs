//! Identity rewrites for binary operations with unknown operands.

use crate::ir::{BinOp, Operand};

pub fn apply(op: BinOp, lhs: &Operand, rhs: &Operand) -> Option<Operand> {
    match (op, lhs, rhs) {
        (BinOp::Add, _, Operand::Const(0)) => Some(lhs.clone()),
        (BinOp::Add, Operand::Const(0), _) => Some(rhs.clone()),
        (BinOp::Sub, _, Operand::Const(0)) => Some(lhs.clone()),
        (BinOp::Mul, _, Operand::Const(1)) => Some(lhs.clone()),
        (BinOp::Mul, Operand::Const(1), _) => Some(rhs.clone()),
        (BinOp::Mul, _, Operand::Const(0)) | (BinOp::Mul, Operand::Const(0), _) => {
            Some(Operand::Const(0))
        }
        (BinOp::Div, _, Operand::Const(1)) => Some(lhs.clone()),
        _ => None,
    }
}
