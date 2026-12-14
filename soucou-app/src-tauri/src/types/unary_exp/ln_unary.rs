use crate::types::expression::{Expr, UnaryFn};

pub struct Ln;
impl UnaryFn for Ln {
    fn name(&self) -> &'static str { "ln" }
    fn eval(&self, x: f64) -> f64 { x.ln() }
    fn derivative(&self, u: &Expr) -> Expr { Expr::Div(
        Box::new(Expr::Num(1.0)),
        Box::new(u.clone()),
    ) }
    fn antiderivative(&self, u: &Expr) -> Expr {Expr::Add(
        Box::new(Expr::Mul(
            Box::new(u.clone()),
            Box::new(Expr::Unary(&Ln,Box::new(u.clone())))
        )),
        Box::new(Expr::Neg(Box::new(u.clone()))),
    ) }
    fn latex(&self, a: &str) -> String { format!("\\ln({a})") }
}