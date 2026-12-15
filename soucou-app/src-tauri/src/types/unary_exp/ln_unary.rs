use crate::error::limit_error::LimitError;
use crate::error::math_error::MathError;
use crate::types::expr_help::Jet;
use crate::types::expr_help::ORDER;
use crate::types::expression::{Expr, UnaryFn};

pub struct Ln;
impl UnaryFn for Ln {
    fn name(&self) -> &'static str {
        "ln"
    }
    fn eval(&self, x: f64) -> Result<f64, MathError> {
        if x <= 0.0 {
            return Err(MathError::Domain {
                func: "ln",
                value: x,
            });
        }
        Ok(x.ln())
    }
    fn derivative(&self, u: &Expr) -> Expr {
        Expr::Div(Box::new(Expr::Num(1.0)), Box::new(u.clone()))
    }
    fn antiderivative(&self, u: &Expr) -> Expr {
        Expr::Add(
            Box::new(Expr::Mul(
                Box::new(u.clone()),
                Box::new(Expr::Unary(&Ln, Box::new(u.clone()))),
            )),
            Box::new(Expr::Neg(Box::new(u.clone()))),
        )
    }
    fn latex(&self, a: &str) -> String {
        format!("\\ln({a})")
    }
    fn eval_jet(&self, u: Jet) -> Result<Jet, LimitError> {
        if u.c[0] <= 0.0 {
            return Err(LimitError::UndefinedDomain);
        }
        let mut res = [0.0; ORDER];
        res[0] = u.c[0].ln();
        for n in 1..ORDER {
            let mut sum = 0.0;
            for i in 1..n {
                sum += (i as f64) * res[i] * u.c[n - i];
            }
            res[n] = (u.c[n] - sum / (n as f64)) / u.c[0];
        }
        Ok(Jet { c: res })
    }
}
