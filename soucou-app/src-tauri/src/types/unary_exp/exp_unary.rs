use crate::types::expression::{Expr, UnaryFn};
use crate::types::unary_exp::cos_unary::Cos;

pub struct Exp;
impl UnaryFn for Exp {
    fn name(&self) -> &'static str { "exp" }
    fn eval(&self, x: f64) -> f64 { x.exp() }
    fn derivative(&self, u: &Expr) -> Expr { Expr::Unary(&Exp, Box::new(u.clone())) }
    fn antiderivative(&self, u: &Expr) -> Expr {Expr::Unary(&Exp, Box::new(u.clone())) }
    fn latex(&self, a: &str) -> String { format!("\\exp({a})") }
}