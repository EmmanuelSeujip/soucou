use soucou_app_lib::types::expression::{neg, Expr, add, mul, div, pow};
use soucou_app_lib::types::unary_exp::ln_unary::Ln;
use crate::{NoTrace, Observer, Rule, Trace};

fn rule_for(e: &Expr, var: &str) -> Rule {
    use Expr::*;
    if !e.depends_on(var) {
        return Rule::Constant; // tout sous-arbre sans la variable = une seule étape
    }
    match e {
        Num(_) => Rule::Constant,
        Var(_) => Rule::Identity,
        Neg(_) => Rule::Negation,
        Add(..) => Rule::Sum,
        Mul(a, b) if !a.depends_on(var) || !b.depends_on(var) => Rule::ConstantFactor,
        Mul(..) => Rule::Product,
        Div(_, b) if !b.depends_on(var) => Rule::ConstantFactor,
        Div(..) => Rule::Quotient,
        Pow(_, b) if !b.depends_on(var) => Rule::PowerConst,
        Pow(..) => Rule::PowerGeneral,
        Unary(..) => Rule::Chain,
    }
}

pub fn derive_with<O: Observer>(e: &Expr, var: &str, obs: &mut O) -> Expr {
    use Expr::*;
    let id = obs.enter(rule_for(e, var), e);

    let result = if !e.depends_on(var) {
        Num(0.0)
    } else {
        match e {
            Num(_) => Num(0.0),
            Var(_) => Num(1.0),
            Neg(a) => neg(derive_with(a, var, obs)),
            Add(a, b) => {
                let da = derive_with(a, var, obs);
                let db = derive_with(b, var, obs);
                add(da, db)
            }
            Mul(a, b) => {
                if !a.depends_on(var) {
                    mul(a.as_ref().clone(), derive_with(b, var, obs))
                } else if !b.depends_on(var) {
                    mul(derive_with(a, var, obs), b.as_ref().clone())
                } else {
                    let da = derive_with(a, var, obs);
                    let db = derive_with(b, var, obs);
                    add(mul(da, b.as_ref().clone()), mul(a.as_ref().clone(), db))
                }
            }
            Div(a, b) => {
                if !b.depends_on(var) {
                    div(derive_with(a, var, obs), b.as_ref().clone())
                } else {
                    let da = derive_with(a, var, obs);
                    let db = derive_with(b, var, obs);
                    div(
                        add(mul(da, b.as_ref().clone()), neg(mul(a.as_ref().clone(), db))),
                        pow(b.as_ref().clone(), Num(2.0)),
                    )
                }
            }
            Pow(a, b) => {
                if !b.depends_on(var) {
                    let da = derive_with(a, var, obs);
                    mul(
                        mul(
                            b.as_ref().clone(),
                            pow(a.as_ref().clone(), add(b.as_ref().clone(), Num(-1.0))),
                        ),
                        da,
                    )
                } else {
                    let da = derive_with(a, var, obs);
                    let db = derive_with(b, var, obs);
                    mul(
                        e.clone(),
                        add(
                            mul(db, Unary(&Ln, a.clone())),
                            div(mul(b.as_ref().clone(), da), a.as_ref().clone()),
                        ),
                    )
                }
            }
            Unary(f, u) => mul(f.derivative(u), derive_with(u, var, obs)), // chaîne
        }
    };

    obs.exit(id, &result);
    result
}

/// Calcul direct, sans enregistrement.
pub fn derive_direct(e: &Expr, var: &str) -> Expr {
    derive_with(e, var, &mut NoTrace)
}

/// Calcul avec trace.
pub fn derive_traced(e: &Expr, var: &str) -> (Expr, Trace) {
    let mut trace = Trace::default();
    let result = derive_with(e, var, &mut trace);
    (result, trace)
}