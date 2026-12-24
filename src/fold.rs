//! Constant folding over the tiny IR.

use std::collections::HashMap;

use crate::ir::{Inst, Module, Operand};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FoldReport {
    pub folded: usize,
}

/// Fold every binary operation whose operands resolve to constants.
///
/// Folded results are emitted as `const` instructions so later uses can be
/// rewritten through the value map.
pub fn fold_module(module: &Module) -> (Module, FoldReport) {
    let mut values: HashMap<String, Operand> = HashMap::new();
    let mut insts = Vec::new();
    let mut report = FoldReport::default();

    for inst in &module.insts {
        match inst {
            Inst::Const { dst, value } => {
                values.insert(dst.clone(), Operand::Const(*value));
                insts.push(inst.clone());
            }
            Inst::Bin { dst, op, lhs, rhs } => {
                let lhs = resolve(&values, lhs);
                let rhs = resolve(&values, rhs);
                let folded = match (&lhs, &rhs) {
                    (Operand::Const(a), Operand::Const(b)) => {
                        op.eval(*a, *b).map(|value| Inst::Const {
                            dst: dst.clone(),
                            value,
                        })
                    }
                    _ => None,
                };
                match folded {
                    Some(inst) => {
                        if let Inst::Const { value, .. } = &inst {
                            values.insert(dst.clone(), Operand::Const(*value));
                        }
                        insts.push(inst);
                        report.folded += 1;
                    }
                    None => {
                        values.insert(dst.clone(), Operand::Var(dst.clone()));
                        insts.push(Inst::Bin {
                            dst: dst.clone(),
                            op: *op,
                            lhs,
                            rhs,
                        });
                    }
                }
            }
        }
    }

    (Module { insts }, report)
}

fn resolve(values: &HashMap<String, Operand>, operand: &Operand) -> Operand {
    match operand {
        Operand::Var(name) => values
            .get(name)
            .cloned()
            .unwrap_or_else(|| operand.clone()),
        Operand::Const(_) => operand.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_constant_chain() {
        let module = Module::parse("a = const 2\nb = add a 3\nc = mul b 4\n").unwrap();
        let (folded, report) = fold_module(&module);
        assert_eq!(report.folded, 2);
        assert_eq!(folded.render(), "a = const 2\nb = const 5\nc = const 20\n");
    }

    #[test]
    fn keeps_unknown_operands() {
        let module = Module::parse("x = add a 3\n").unwrap();
        let (folded, report) = fold_module(&module);
        assert_eq!(report.folded, 0);
        assert_eq!(folded.render(), "x = add a 3\n");
    }

    #[test]
    fn propagates_constants_into_remaining_ops() {
        let module = Module::parse("a = const 6\nb = mul a 7\nd = add b x\n").unwrap();
        let (folded, report) = fold_module(&module);
        assert_eq!(report.folded, 1);
        assert_eq!(folded.render(), "a = const 6\nb = const 42\nd = add 42 x\n");
    }

    #[test]
    fn leaves_division_by_zero_unfolded() {
        let module = Module::parse("t = div 10 0\n").unwrap();
        let (folded, report) = fold_module(&module);
        assert_eq!(report.folded, 0);
        assert_eq!(folded.render(), "t = div 10 0\n");
    }
}
