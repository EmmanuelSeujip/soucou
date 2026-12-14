use crate::types::expression::{Expr, UnaryFn};
use crate::types::unary_exp::sin_unary::Sin;

pub struct Cos;
impl UnaryFn for Cos {
    fn name(&self) -> &'static str { "cos" }
    fn eval(&self, x: f64) -> f64 { x.cos() }
    fn derivative(&self, u: &Expr) -> Expr { Expr::Neg(Box::new(Expr::Unary(&Sin, Box::new(u.clone())))) }
    fn antiderivative(&self, u: &Expr) -> Expr { Expr::Unary(&Sin, Box::new(u.clone()))}
    fn latex(&self, a: &str) -> String { format!("\\cos({a})") }
}