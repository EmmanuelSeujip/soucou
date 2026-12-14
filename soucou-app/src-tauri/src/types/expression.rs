use std::collections::HashMap;
use crate::error::math_error::MathError;
pub type Env = HashMap<String, f64>;
fn finite(v: f64) -> Result<f64, MathError> {
    if v.is_finite() { Ok(v) } else { Err(MathError::NotFinite) }
}
pub trait UnaryFn: Sync {
    fn name(&self) -> &'static str;
    fn eval(&self, x: f64) -> f64;
    fn derivative(&self, u: &Expr) -> Expr;
    fn antiderivative(&self, u: &Expr) -> Expr;
    fn latex(&self, arg: &str) -> String;
    fn eval_jet(&self, u: Jet) -> Result<Jet, LimitError>;
}
#[derive(Clone)]
pub enum Expr {
    Num(f64),
    Var(String),
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Pow(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Unary(&'static dyn UnaryFn, Box<Expr>),
}

pub fn neg(a: Expr) -> Expr { Expr::Neg(Box::new(a)) }
pub fn add(a: Expr, b: Expr) -> Expr { Expr::Add(Box::new(a), Box::new(b)) }
pub fn mul(a: Expr, b: Expr) -> Expr { Expr::Mul(Box::new(a), Box::new(b)) }
pub fn div(a: Expr, b: Expr) -> Expr { Expr::Div(Box::new(a), Box::new(b)) }
pub fn pow(a: Expr, b: Expr) -> Expr { Expr::Pow(Box::new(a), Box::new(b)) }
fn is(e: &Expr, v: f64) -> bool { matches!(e, Expr::Num(n) if *n == v) }

impl Expr {
    pub fn depends_on(&self, var: &str) -> bool {
        use Expr::*;
        match self {
            Num(_) => false,
            Var(n) => n == var,
            Neg(e) => e.depends_on(var),
            Add(a, b) | Mul(a, b) | Div(a, b) | Pow(a, b) => a.depends_on(var) || b.depends_on(var),
            Unary(_, u) => u.depends_on(var),
        }
    }

    pub fn eval(&self, env: &Env) -> Result<f64, MathError> {
        use Expr::*;
        let v = match self {
            Num(n) => *n,
            Var(name) => *env.get(name).ok_or_else(|| MathError::UnknownVariable(name.clone()))?,
            Neg(e) => -e.eval(env)?,
            Add(a, b) => a.eval(env)? + b.eval(env)?,
            Mul(a, b) => a.eval(env)? * b.eval(env)?,
            Div(a, b) => {
                let d = b.eval(env)?;
                if d == 0.0 { return Err(MathError::DivisionByZero); }
                a.eval(env)? / d
            }
            Pow(a, b) => {
                let base = a.eval(env)?;
                let r = base.powf(b.eval(env)?);
                if r.is_nan() { return Err(MathError::Domain { func: "puissance", value: base }); }
                r
            }
            Unary(f, u) => f.eval(u.eval(env)?)?,
        };
        finite(v)
    }

    // ---------- Dérivée ----------
    // Ne peut pas échouer : elle est définie pour tous les cas de l'enum.
    // Les erreurs (division par zéro, domaine) n'apparaissent qu'à l'évaluation.
    pub fn derive(&self, var: &str) -> Expr {
        use Expr::*;
        match self {
            Num(_) => Num(0.0),
            Var(v) => Num(if v == var { 1.0 } else { 0.0 }),
            Neg(e) => neg(e.derive(var)),
            Add(a, b) => add(a.derive(var), b.derive(var)),
            Mul(a, b) => add(
                mul(a.derive(var), b.as_ref().clone()),
                mul(a.as_ref().clone(), b.derive(var)),
            ),
            // (a'b − ab') / b²
            Div(a, b) => div(
                add(mul(a.derive(var), b.as_ref().clone()), neg(mul(a.as_ref().clone(), b.derive(var)))),
                pow(b.as_ref().clone(), Num(2.0)),
            ),
            Pow(a, b) => {
                let (da, db) = (a.derive(var), b.derive(var));
                if !b.depends_on(var) {
                    // b · a^(b−1) · a'
                    mul(
                        mul(b.as_ref().clone(), pow(a.as_ref().clone(), add(b.as_ref().clone(), Num(-1.0)))),
                        da,
                    )
                } else {
                    mul(
                        self.clone(),
                        add(
                            mul(db, Unary(&Ln, a.clone())),
                            div(mul(b.as_ref().clone(), da), a.as_ref().clone()),
                        ),
                    )
                }
            }
            Unary(f, u) => mul(f.derivative(u), u.derive(var)), // règle de la chaîne
        }
    }

    pub fn primitive(&self, var: &str) -> Result<Expr, MathError> {
        Ok(self.primitive_raw(var)?.simplify())
    }

    fn primitive_raw(&self, var: &str) -> Result<Expr, MathError> {
        use Expr::*;
        let x = || Var(var.to_string());

        if !self.depends_on(var) {
            return Ok(mul(self.clone(), x()));
        }
        match self {
            Num(_) => Ok(mul(self.clone(), x())),
            Var(_) => Ok(mul(Num(0.5), pow(x(), Num(2.0)))),
            Neg(e) => Ok(neg(e.primitive_raw(var)?)),
            Add(a, b) => Ok(add(a.primitive_raw(var)?, b.primitive_raw(var)?)),
            Mul(a, b) => {
                if !a.depends_on(var) {
                    Ok(mul(a.as_ref().clone(), b.primitive_raw(var)?))
                } else if !b.depends_on(var) {
                    Ok(mul(a.primitive_raw(var)?, b.as_ref().clone()))
                } else {
                    Err(MathError::Unsupported("produit de deux fonctions de la variable".into()))
                }
            }
            Div(a, b) => {
                if !b.depends_on(var) {
                    // dénominateur constant : ∫ a/c = (∫a)/c
                    Ok(div(a.primitive_raw(var)?, b.as_ref().clone()))
                } else {
                    // a / b(x) → a · b^(-1), traité par les règles du produit et de la puissance
                    mul(a.as_ref().clone(), pow(b.as_ref().clone(), Num(-1.0))).primitive_raw(var)
                }
            }
            Pow(base, exp) => {
                let a = linear_coeff(base, var)?;
                let n = match exp.as_ref() {
                    Num(n) => *n,
                    _ => return Err(MathError::Unsupported("exposant non constant".into())),
                };
                if n == -1.0 {
                    Ok(mul(Num(1.0 / a), Unary(&Ln, base.clone()))) // note : ln|·| non géré
                } else {
                    Ok(mul(Num(1.0 / (a * (n + 1.0))), pow(base.as_ref().clone(), Num(n + 1.0))))
                }
            }
            // substitution linéaire : ∫ f(ax+b) = F(ax+b)/a
            Unary(f, u) => {
                let a = linear_coeff(u, var)?;
                let big_f = f.antiderivative(u).ok_or_else(|| {
                    MathError::Unsupported(format!("primitive de {}", f.name()))
                })?;
                Ok(mul(Num(1.0 / a), big_f))
            }
        }
    }
    pub fn simplify(&self) -> Expr {
        use Expr::*;
        match self {
            Num(_) | Var(_) => self.clone(),
            Neg(e) => match e.simplify() {
                Neg(inner) => *inner,
                Num(n) => Num(-n),
                s => Neg(Box::new(s)),
            },
            Add(a, b) => {
                let (a, b) = (a.simplify(), b.simplify());
                if let (Num(x), Num(y)) = (&a, &b) { return Num(x + y); }
                if is(&a, 0.0) { return b; }
                if is(&b, 0.0) { return a; }
                add(a, b)
            }
            Mul(a, b) => {
                let (a, b) = (a.simplify(), b.simplify());
                if let (Num(x), Num(y)) = (&a, &b) { return Num(x * y); }
                if is(&a, 0.0) || is(&b, 0.0) { return Num(0.0); }
                if is(&a, 1.0) { return b; }
                if is(&b, 1.0) { return a; }
                if is(&a, -1.0) { return neg(b).simplify(); }
                if is(&b, -1.0) { return neg(a).simplify(); }
                mul(a, b)
            }
            Div(a, b) => {
                let (a, b) = (a.simplify(), b.simplify());
                // on ne simplifie JAMAIS une division par zéro : l'erreur doit rester visible à l'évaluation
                if is(&b, 0.0) { return div(a, b); }
                if let (Num(x), Num(y)) = (&a, &b) { return Num(x / y); }
                if is(&b, 1.0) { return a; }
                if is(&a, 0.0) { return Num(0.0); }
                div(a, b)
            }
            Pow(a, b) => {
                let (a, b) = (a.simplify(), b.simplify());
                if let (Num(x), Num(y)) = (&a, &b) {
                    let r = x.powf(*y);
                    if r.is_finite() { return Num(r); }
                }
                if is(&b, 0.0) { return Num(1.0); }
                if is(&b, 1.0) { return a; }
                pow(a, b)
            }
            Unary(f, u) => Unary(*f, Box::new(u.simplify())),
        }
    }
}

fn linear_coeff(u: &Expr, var: &str) -> Result<f64, MathError> {
    match u.derive(var).simplify() {
        Expr::Num(a) if a != 0.0 => Ok(a),
        _ => Err(MathError::Unsupported("argument non linéaire en la variable".into())),
    }
}