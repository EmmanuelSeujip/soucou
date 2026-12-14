use crate::types::expression::{Expr, UnaryFn};
use crate::types::unary_exp::cos_unary::Cos;

pub struct Tan;
impl UnaryFn for Tan {
    fn name(&self) -> &'static str { "tan" }
    fn eval(&self, x: f64) -> f64 { x.tan() }
    fn derivative(&self, u: &Expr) -> Expr { Expr::Div(
        Box::new(Expr::Num(1.0)),
        Box::new(Expr::Pow(
            Box::new(Expr::Unary(&Cos, Box::new(u.clone()))),
            Box::new(Expr::Num(2.0)))
            )
    )}
    fn antiderivative(&self, u: &Expr) -> Expr {Expr::Neg(Box::new(Expr::Unary(&Cos, Box::new(u.clone()))))    }
    fn latex(&self, a: &str) -> String { format!("\\sin({a})") }
}