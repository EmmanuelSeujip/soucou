use crate::error::limit_error::LimitError;
use crate::error::math_error::MathError;
use crate::types::expr_help::{Jet, ORDER};
use crate::types::expression::{Expr, UnaryFn};

pub struct Abs;

impl UnaryFn for Abs {
    fn name(&self) -> &'static str {
        "abs"
    }
    fn eval(&self, x: f64) -> Result<f64, MathError> {
        Ok(x.abs())
    }
    fn derivative(&self, u: &Expr) -> Expr {
        Expr::Div(
            Box::new(u.clone()),
            Box::new(Expr::Unary(&Abs, Box::new(u.clone()))),
        )
    }
    fn antiderivative(&self, u: &Expr) -> Expr {
        Expr::Mul(
            Box::new(Expr::Num(0.5)),
            Box::new(Expr::Mul(
                Box::new(u.clone()),
                Box::new(Expr::Unary(&Abs, Box::new(u.clone()))),
            )),
        )
    }
    fn latex(&self, arg: &str) -> String {
        format!("\\left|{arg}\\right|")
    }
    fn eval_jet(&self, u: Jet) -> Result<Jet, LimitError> {
        if u.c[0] == 0.0 {
            return Err(LimitError::UndefinedDomain);
        }
        let sign = u.c[0].signum();
        let mut coefficients = [0.0; ORDER];
        for (result, coefficient) in coefficients.iter_mut().zip(u.c) {
            *result = sign * coefficient;
        }
        Ok(Jet { c: coefficients })
    }
}
