use crate::error::limit_error::LimitError;
use crate::types::expr_help::{Jet, ORDER};
use crate::types::expression::{Expr, UnaryFn};
use crate::types::unary_exp::sin_unary::Sin;

pub struct Cos;
impl UnaryFn for Cos {
    fn name(&self) -> &'static str {
        "cos"
    }
    fn eval(&self, x: f64) -> Result<f64, crate::error::math_error::MathError> {
        Ok(x.cos())
    }
    fn derivative(&self, u: &Expr) -> Expr {
        Expr::Neg(Box::new(Expr::Unary(&Sin, Box::new(u.clone()))))
    }
    fn antiderivative(&self, u: &Expr) -> Expr {
        Expr::Unary(&Sin, Box::new(u.clone()))
    }
    fn latex(&self, a: &str) -> String {
        format!("\\cos({a})")
    }
    fn eval_jet(&self, u: Jet) -> Result<Jet, LimitError> {
        let mut sin = [0.0; ORDER];
        let mut cos = [0.0; ORDER];
        sin[0] = u.c[0].sin();
        cos[0] = u.c[0].cos();
        for n in 1..ORDER {
            for i in 1..=n {
                let factor = (i as f64) * u.c[i];
                sin[n] += factor * cos[n - i];
                cos[n] -= factor * sin[n - i];
            }
            sin[n] /= n as f64;
            cos[n] /= n as f64;
        }
        Ok(Jet { c: cos })
    }
}
