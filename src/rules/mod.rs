//! Algebraic rewrite rules for the constant-folding pass.

pub mod identity;

use crate::ir::{BinOp, Operand};

/// Return a simpler operand equivalent to `op lhs rhs`, if a rule applies.
pub fn simplify(op: BinOp, lhs: &Operand, rhs: &Operand) -> Option<Operand> {
    identity::apply(op, lhs, rhs)
}
