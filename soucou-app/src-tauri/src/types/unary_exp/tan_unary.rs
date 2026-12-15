use crate::error::limit_error::LimitError;
use crate::error::math_error::MathError;
use crate::types::expr_help::{Jet, ORDER};
use crate::types::expression::{Expr, UnaryFn};
use crate::types::unary_exp::cos_unary::Cos;
use crate::types::unary_exp::ln_unary::Ln;

pub struct Tan;
impl UnaryFn for Tan {
    fn name(&self) -> &'static str {
        "tan"
    }
    fn eval(&self, x: f64) -> Result<f64, MathError> {
        if x.cos().abs() <= f64::EPSILON {
            return Err(MathError::Domain {
                func: "tan",
                value: x,
            });
        }
        Ok(x.tan())
    }
    fn derivative(&self, u: &Expr) -> Expr {
        Expr::Div(
            Box::new(Expr::Num(1.0)),
            Box::new(Expr::Pow(
                Box::new(Expr::Unary(&Cos, Box::new(u.clone()))),
                Box::new(Expr::Num(2.0)),
            )),
        )
    }
    fn antiderivative(&self, u: &Expr) -> Expr {
        Expr::Neg(Box::new(Expr::Unary(
            &Ln,
            Box::new(Expr::Unary(
                &crate::types::unary_exp::abs_unary::Abs,
                Box::new(Expr::Unary(&Cos, Box::new(u.clone()))),
            )),
        )))
    }
    fn latex(&self, a: &str) -> String {
        format!("\\tan({a})")
    }
    fn eval_jet(&self, u: Jet) -> Result<Jet, LimitError> {
        let sine = crate::types::unary_exp::sin_unary::Sin.eval_jet(u)?;
        let cosine = Cos.eval_jet(u)?;
        let mut result = [0.0; ORDER];
        if cosine.c[0].abs() <= f64::EPSILON {
            return Err(LimitError::NoLimit);
        }
        for n in 0..ORDER {
            let mut value = sine.c[n];
            for i in 1..=n {
                value -= cosine.c[i] * result[n - i];
            }
            result[n] = value / cosine.c[0];
        }
        Ok(Jet { c: result })
    }
}
