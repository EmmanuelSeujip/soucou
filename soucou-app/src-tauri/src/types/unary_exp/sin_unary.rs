use crate::error::limit_error::LimitError;
use crate::types::expr_help::Jet;
use crate::types::expr_help::ORDER;
use crate::types::expression::{Expr, UnaryFn};
use crate::types::unary_exp::cos_unary::Cos;

pub struct Sin;
impl UnaryFn for Sin {
    fn name(&self) -> &'static str {
        "sin"
    }
    fn eval(&self, x: f64) -> Result<f64, crate::error::math_error::MathError> {
        Ok(x.sin())
    }
    fn derivative(&self, u: &Expr) -> Expr {
        Expr::Unary(&Cos, Box::new(u.clone()))
    }
    fn antiderivative(&self, u: &Expr) -> Expr {
        Expr::Neg(Box::new(Expr::Unary(&Cos, Box::new(u.clone()))))
    }
    fn latex(&self, a: &str) -> String {
        format!("\\sin({a})")
    }
    fn eval_jet(&self, u: Jet) -> Result<Jet, LimitError> {
        let mut s = [0.0; ORDER];
        let mut c = [0.0; ORDER];
        s[0] = u.c[0].sin();
        c[0] = u.c[0].cos();
        for n in 1..ORDER {
            let (mut sum_s, mut sum_c) = (0.0, 0.0);
            for i in 1..=n {
                let f = (i as f64) * u.c[i];
                sum_s += f * c[n - i];
                sum_c -= f * s[n - i];
            }
            s[n] = sum_s / (n as f64);
            c[n] = sum_c / (n as f64);
        }
        Ok(Jet { c: s })
    }
}
