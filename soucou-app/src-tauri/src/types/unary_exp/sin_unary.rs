use crate::types::expression::{Expr, UnaryFn};
use crate::types::unary_exp::cos_unary::Cos;

pub struct Sin;
impl UnaryFn for Sin {
    fn name(&self) -> &'static str { "sin" }
    fn eval(&self, x: f64) -> f64 { x.sin() }
    fn derivative(&self, u: &Expr) -> Expr { Expr::Unary(&Cos, Box::new(u.clone())) }
    fn antiderivative(&self, u: &Expr) -> Expr {Expr::Neg(Box::new(Expr::Unary(&Cos, Box::new(u.clone()))))    }
    fn latex(&self, a: &str) -> String { format!("\\sin({a})") }
}