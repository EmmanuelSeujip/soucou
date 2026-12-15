use crate::error::limit_error::LimitError;
use crate::types::expr_help::{Jet, ORDER};
use crate::types::expression::{Expr, UnaryFn};

pub struct Exp;
impl UnaryFn for Exp {
    fn name(&self) -> &'static str {
        "exp"
    }
    fn eval(&self, x: f64) -> Result<f64, crate::error::math_error::MathError> {
        Ok(x.exp())
    }
    fn derivative(&self, u: &Expr) -> Expr {
        Expr::Unary(&Exp, Box::new(u.clone()))
    }
    fn antiderivative(&self, u: &Expr) -> Expr {
        Expr::Unary(&Exp, Box::new(u.clone()))
    }
    fn latex(&self, a: &str) -> String {
        format!("\\exp({a})")
    }
    fn eval_jet(&self, u: Jet) -> Result<Jet, LimitError> {
        let mut result = [0.0; ORDER];
        result[0] = u.c[0].exp();
        for n in 1..ORDER {
            let mut sum = 0.0;
            for i in 1..=n {
                sum += (i as f64) * u.c[i] * result[n - i];
            }
            result[n] = sum / n as f64;
        }
        Ok(Jet { c: result })
    }
}
