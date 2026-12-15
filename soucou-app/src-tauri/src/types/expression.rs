use crate::error::limit_error::LimitError;
use crate::error::math_error::MathError;
use crate::types::expr_help::{Jet, Series};
use crate::types::unary_exp::exp_unary::Exp;
use crate::types::unary_exp::ln_unary::Ln;
use std::collections::HashMap;

/// Valeurs assignées aux variables autres que celle évaluée.
pub type Env = HashMap<String, f64>;

fn finite(v: f64) -> Result<f64, MathError> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(MathError::NotFinite)
    }
}

/// Opérations d'une fonction unaire utilisables par l'arbre d'expression.
pub trait UnaryFn: Sync {
    /// Nom de la fonction, utilisé pour les erreurs et la présentation.
    fn name(&self) -> &'static str;
    /// Évalue la fonction unaire et signale les erreurs de domaine.
    fn eval(&self, x: f64) -> Result<f64, MathError>;
    /// Dérivée de la fonction unaire composée avec `u`.
    fn derivative(&self, u: &Expr) -> Expr;
    /// Primitive de la fonction unaire composée avec `u`.
    fn antiderivative(&self, u: &Expr) -> Expr;
    /// Représentation LaTeX de la fonction appliquée à `arg`.
    fn latex(&self, arg: &str) -> String;
    /// Évalue le développement de Taylor de la fonction au jet `u`.
    fn eval_jet(&self, u: Jet) -> Result<Jet, LimitError>;
}

/// Arbre représentant une expression mathématique.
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

/// Construit l'opposé d'une expression.
pub fn neg(a: Expr) -> Expr {
    Expr::Neg(Box::new(a))
}
/// Construit la somme de deux expressions.
pub fn add(a: Expr, b: Expr) -> Expr {
    Expr::Add(Box::new(a), Box::new(b))
}
/// Construit le produit de deux expressions.
pub fn mul(a: Expr, b: Expr) -> Expr {
    Expr::Mul(Box::new(a), Box::new(b))
}
/// Construit le quotient de deux expressions.
pub fn div(a: Expr, b: Expr) -> Expr {
    Expr::Div(Box::new(a), Box::new(b))
}
/// Construit une puissance.
pub fn pow(a: Expr, b: Expr) -> Expr {
    Expr::Pow(Box::new(a), Box::new(b))
}
fn is(e: &Expr, v: f64) -> bool {
    matches!(e, Expr::Num(n) if *n == v)
}

impl Expr {
    /// Indique si l'expression contient la variable demandée.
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

    /// Évalue l'expression avec les valeurs de variables fournies.
    pub fn eval(&self, env: &Env) -> Result<f64, MathError> {
        use Expr::*;
        let v = match self {
            Num(n) => *n,
            Var(name) => *env
                .get(name)
                .ok_or_else(|| MathError::UnknownVariable(name.clone()))?,
            Neg(e) => -e.eval(env)?,
            Add(a, b) => a.eval(env)? + b.eval(env)?,
            Mul(a, b) => a.eval(env)? * b.eval(env)?,
            Div(a, b) => {
                let d = b.eval(env)?;
                if d == 0.0 {
                    return Err(MathError::DivisionByZero);
                }
                a.eval(env)? / d
            }
            Pow(a, b) => {
                let base = a.eval(env)?;
                let r = base.powf(b.eval(env)?);
                if r.is_nan() {
                    return Err(MathError::Domain {
                        func: "puissance",
                        value: base,
                    });
                }
                r
            }
            Unary(f, u) => f.eval(u.eval(env)?)?,
        };
        finite(v)
    }

    /// Calcule symboliquement la dérivée par rapport à `var`.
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
                add(
                    mul(a.derive(var), b.as_ref().clone()),
                    neg(mul(a.as_ref().clone(), b.derive(var))),
                ),
                pow(b.as_ref().clone(), Num(2.0)),
            ),
            Pow(a, b) => {
                let (da, db) = (a.derive(var), b.derive(var));
                if !b.depends_on(var) {
                    // b · a^(b−1) · a'
                    mul(
                        mul(
                            b.as_ref().clone(),
                            pow(a.as_ref().clone(), add(b.as_ref().clone(), Num(-1.0))),
                        ),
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

    /// Calcule une primitive parmi les formes prises en charge.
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
                    Err(MathError::Unsupported(
                        "produit de deux fonctions de la variable".into(),
                    ))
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
                    Ok(mul(
                        Num(1.0 / a),
                        Unary(
                            &Ln,
                            Box::new(Unary(
                                &crate::types::unary_exp::abs_unary::Abs,
                                base.clone(),
                            )),
                        ),
                    ))
                } else {
                    Ok(mul(
                        Num(1.0 / (a * (n + 1.0))),
                        pow(base.as_ref().clone(), Num(n + 1.0)),
                    ))
                }
            }
            // substitution linéaire : ∫ f(ax+b) = F(ax+b)/a
            Unary(f, u) => {
                let a = linear_coeff(u, var)?;
                let big_f = f.antiderivative(u);
                Ok(mul(Num(1.0 / a), big_f))
            }
        }
    }

    /// Simplifie récursivement l'expression sans supprimer les divisions par zéro.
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
                if let (Num(x), Num(y)) = (&a, &b) {
                    return Num(x + y);
                }
                if is(&a, 0.0) {
                    return b;
                }
                if is(&b, 0.0) {
                    return a;
                }
                add(a, b)
            }
            Mul(a, b) => {
                let (a, b) = (a.simplify(), b.simplify());
                if let (Num(x), Num(y)) = (&a, &b) {
                    return Num(x * y);
                }
                if is(&a, 1.0) {
                    return b;
                }
                if is(&b, 1.0) {
                    return a;
                }
                if is(&a, -1.0) {
                    return neg(b).simplify();
                }
                if is(&b, -1.0) {
                    return neg(a).simplify();
                }
                mul(a, b)
            }
            Div(a, b) => {
                let (a, b) = (a.simplify(), b.simplify());
                // on ne simplifie JAMAIS une division par zéro : l'erreur doit rester visible à l'évaluation
                if is(&b, 0.0) {
                    return div(a, b);
                }
                if let (Num(x), Num(y)) = (&a, &b) {
                    return Num(x / y);
                }
                if is(&b, 1.0) {
                    return a;
                }
                div(a, b)
            }
            Pow(a, b) => {
                let (a, b) = (a.simplify(), b.simplify());
                if let (Num(x), Num(y)) = (&a, &b) {
                    let r = x.powf(*y);
                    if r.is_finite() {
                        return Num(r);
                    }
                }
                if is(&b, 0.0) {
                    return Num(1.0);
                }
                if is(&b, 1.0) {
                    return a;
                }
                pow(a, b)
            }
            Unary(f, u) => Unary(*f, Box::new(u.simplify())),
        }
    }

    /// Calcule la limite en une valeur finie ou à l'infini à l'aide de séries de Taylor.
    ///
    /// Les fonctions analytiques sont développées avec cinq coefficients (degrés 0 à 4).
    /// Les variables autres que `var` doivent être définies dans `env`. Pour une limite
    /// finie, les deux côtés sont comparés;
    /// pour les infinis, le développement est effectué avec `t -> 0+`.
    pub fn limit(&self, var: &str, target: Target, env: &Env) -> Result<f64, LimitError> {
        match target {
            Target::Finite(point) => {
                if !point.is_finite() {
                    return Err(LimitError::UndefinedDomain);
                }
                let right = self.limit_side(var, Series::variable_at_zero(1.0), point, env);
                let left = self.limit_side(var, Series::variable_at_zero(-1.0), point, env);
                if same_limit_result(&left, &right) {
                    left
                } else {
                    Err(LimitError::NoLimit)
                }
            }
            Target::PosInf => self.limit_side(var, Series::variable_at_infinity(1.0), 0.0, env),
            Target::NegInf => self.limit_side(var, Series::variable_at_infinity(-1.0), 0.0, env),
        }
    }

    fn limit_side(
        &self,
        var: &str,
        local_variable: Series,
        point: f64,
        env: &Env,
    ) -> Result<f64, LimitError> {
        let variable = match local_variable.leading_power() {
            Some(power) if power < 0 => local_variable,
            _ => Series::constant(point).add(local_variable),
        };
        let series = self.eval_series(var, &variable, env)?;
        if series.is_truncated() {
            return Err(LimitError::ZeroDivZeroOrderExceeded);
        }
        let leading_power = series.leading_power();
        match leading_power {
            None => Ok(0.0),
            Some(power) if power < 0 => {
                if series.coefficient(power) > 0.0 {
                    Err(LimitError::DivergesPosInf)
                } else {
                    Err(LimitError::DivergesNegInf)
                }
            }
            Some(0) => Ok(series.coefficient(0)),
            Some(_) => Ok(0.0),
        }
    }

    fn eval_series(&self, var: &str, variable: &Series, env: &Env) -> Result<Series, LimitError> {
        use Expr::*;
        match self {
            Num(value) => Ok(Series::constant(*value)),
            Var(name) if name == var => Ok(*variable),
            Var(name) => match env.get(name).copied() {
                Some(value) if value.is_finite() => Ok(Series::constant(value)),
                Some(_) => Err(LimitError::UndefinedDomain),
                None => Err(LimitError::UnknownVariable(name.clone())),
            },
            Neg(expression) => Ok(expression.eval_series(var, variable, env)?.neg()),
            Add(left, right) => Ok(left
                .eval_series(var, variable, env)?
                .add(right.eval_series(var, variable, env)?)),
            Mul(left, right) => Ok(left
                .eval_series(var, variable, env)?
                .mul(right.eval_series(var, variable, env)?)),
            Div(numerator, denominator) => {
                let numerator = numerator.eval_series(var, variable, env)?;
                let denominator = denominator.eval_series(var, variable, env)?;
                numerator
                    .div(denominator)
                    .ok_or(LimitError::ZeroDivZeroOrderExceeded)
            }
            Pow(base, exponent) => {
                let base = base.eval_series(var, variable, env)?;
                let exponent = exponent.eval_series(var, variable, env)?;
                eval_power_series(base, exponent)
            }
            Unary(function, argument) => {
                let argument = argument.eval_series(var, variable, env)?;
                eval_unary_series(*function, argument)
            }
        }
    }
}

fn linear_coeff(u: &Expr, var: &str) -> Result<f64, MathError> {
    match u.derive(var).simplify() {
        Expr::Num(a) if a != 0.0 => Ok(a),
        _ => Err(MathError::Unsupported(
            "argument non linéaire en la variable".into(),
        )),
    }
}

/// Point vers lequel tend la variable lors du calcul d'une limite.
#[derive(Clone, Copy, Debug)]
pub enum Target {
    /// Valeur réelle finie.
    Finite(f64),
    /// Tendance vers `+∞`.
    PosInf,
    /// Tendance vers `-∞`.
    NegInf,
}

impl Expr {
    /// Remplace toutes les occurrences de `var` par `replacement`.
    pub fn substitute(&self, var: &str, replacement: &Expr) -> Expr {
        match self {
            Expr::Num(v) => Expr::Num(*v),
            Expr::Var(name) if name == var => replacement.clone(),
            Expr::Var(name) => Expr::Var(name.clone()),
            Expr::Neg(a) => Expr::Neg(Box::new(a.substitute(var, replacement))),
            Expr::Add(a, b) => Expr::Add(
                Box::new(a.substitute(var, replacement)),
                Box::new(b.substitute(var, replacement)),
            ),
            Expr::Mul(a, b) => Expr::Mul(
                Box::new(a.substitute(var, replacement)),
                Box::new(b.substitute(var, replacement)),
            ),
            Expr::Div(a, b) => Expr::Div(
                Box::new(a.substitute(var, replacement)),
                Box::new(b.substitute(var, replacement)),
            ),
            Expr::Pow(a, b) => Expr::Pow(
                Box::new(a.substitute(var, replacement)),
                Box::new(b.substitute(var, replacement)),
            ),
            Expr::Unary(f, a) => Expr::Unary(*f, Box::new(a.substitute(var, replacement))),
        }
    }

    /// Réécrit les puissances non entières constantes sous la forme `exp(v * ln(u))`.
    pub fn normalize_for_limit(&self) -> Expr {
        match self {
            Expr::Pow(u, v) => {
                let u_norm = u.normalize_for_limit();
                let v_norm = v.normalize_for_limit();
                // Si l'exposant est une constante, on garde Pow pour autoriser u <= 0 (ex: x^2)
                if let Expr::Num(_) = v_norm {
                    Expr::Pow(Box::new(u_norm), Box::new(v_norm))
                } else {
                    // u^v = exp(v * ln(u))
                    Expr::Unary(
                        &Exp,
                        Box::new(Expr::Mul(
                            Box::new(v_norm),
                            Box::new(Expr::Unary(&Ln, Box::new(u_norm))),
                        )),
                    )
                }
            }
            Expr::Neg(a) => Expr::Neg(Box::new(a.normalize_for_limit())),
            Expr::Add(a, b) => Expr::Add(
                Box::new(a.normalize_for_limit()),
                Box::new(b.normalize_for_limit()),
            ),
            Expr::Mul(a, b) => Expr::Mul(
                Box::new(a.normalize_for_limit()),
                Box::new(b.normalize_for_limit()),
            ),
            Expr::Div(a, b) => Expr::Div(
                Box::new(a.normalize_for_limit()),
                Box::new(b.normalize_for_limit()),
            ),
            Expr::Unary(f, a) => Expr::Unary(*f, Box::new(a.normalize_for_limit())),
            other => other.clone(),
        }
    }
}

fn eval_unary_series(
    function: &'static dyn UnaryFn,
    argument: Series,
) -> Result<Series, LimitError> {
    if argument.is_truncated() {
        return Err(LimitError::ZeroDivZeroOrderExceeded);
    }
    if let Some(power) = argument.leading_power().filter(|power| *power < 0) {
        let leading_value = argument.coefficient(power);
        return match function.name() {
            "exp" if leading_value < 0.0 => Ok(Series::zero()),
            "exp" => Err(LimitError::DivergesPosInf),
            "ln" if leading_value > 0.0 => Err(LimitError::DivergesPosInf),
            "ln" => Err(LimitError::UndefinedDomain),
            "abs" if leading_value < 0.0 => Ok(argument.neg()),
            "abs" => Ok(argument),
            _ => Err(LimitError::NoLimit),
        };
    }

    let constant = argument.coefficient(0);
    if function.name() == "ln" {
        if constant == 0.0 {
            return match argument.leading_power() {
                Some(power) if argument.coefficient(power) > 0.0 => Err(LimitError::DivergesNegInf),
                Some(_) => Err(LimitError::UndefinedDomain),
                None => Err(LimitError::ZeroDivZeroOrderExceeded),
            };
        }
        if constant < 0.0 {
            return Err(LimitError::UndefinedDomain);
        }
    }
    if function.name() == "abs" && constant == 0.0 {
        let sign = argument
            .leading_power()
            .map(|power| argument.coefficient(power).signum())
            .unwrap_or(1.0);
        return Ok(if sign < 0.0 { argument.neg() } else { argument });
    }

    let jet = argument
        .to_jet()
        .ok_or(LimitError::UnsupportedInfinityVar)?;
    function.eval_jet(jet).map(Series::from_jet)
}

fn eval_power_series(base: Series, exponent: Series) -> Result<Series, LimitError> {
    if exponent.is_constant() {
        let power = exponent.coefficient(0);
        if power.fract() == 0.0 && power.abs() <= 1024.0 {
            return base
                .powi(power as i32)
                .ok_or(LimitError::ZeroDivZeroOrderExceeded);
        }

        if let Some(base_power) = base.leading_power() {
            let leading_value = base.coefficient(base_power);
            if leading_value <= 0.0 {
                return Err(LimitError::UndefinedDomain);
            }
            if base_power > 0 {
                return if power > 0.0 {
                    Ok(Series::zero())
                } else {
                    Err(LimitError::DivergesPosInf)
                };
            }
            if base_power < 0 {
                return if power > 0.0 {
                    Err(LimitError::DivergesPosInf)
                } else {
                    Ok(Series::zero())
                };
            }
        }
    }

    let base_value = base.coefficient(0);
    if let (Some(base_power), Some(exponent_power)) =
        (base.leading_power(), exponent.leading_power())
    {
        let base_leading_value = base.coefficient(base_power);
        let exponent_leading_value = exponent.coefficient(exponent_power);
        if base_power != 0 && exponent_power > 0 {
            return if base_leading_value > 0.0 {
                Ok(Series::constant(1.0))
            } else {
                Err(LimitError::UndefinedDomain)
            };
        }
        if base_power > 0 && exponent_power < 0 {
            return if base_leading_value > 0.0 && exponent_leading_value > 0.0 {
                Ok(Series::zero())
            } else if base_leading_value > 0.0 {
                Err(LimitError::DivergesPosInf)
            } else {
                Err(LimitError::UndefinedDomain)
            };
        }
        if base_power < 0 && exponent_power < 0 {
            return if base_leading_value > 0.0 && exponent_leading_value > 0.0 {
                Err(LimitError::DivergesPosInf)
            } else if base_leading_value > 0.0 {
                Ok(Series::zero())
            } else {
                Err(LimitError::UndefinedDomain)
            };
        }
    }

    if base.leading_power() == Some(0) && base_value > 0.0 {
        let logarithm = eval_unary_series(&Ln, base)?;
        let product = exponent.mul(logarithm);
        return eval_unary_series(&Exp, product);
    }
    Err(LimitError::UnsupportedInfinityVar)
}

fn same_limit_result(left: &Result<f64, LimitError>, right: &Result<f64, LimitError>) -> bool {
    match (left, right) {
        (Ok(left), Ok(right)) => {
            (left - right).abs() <= 1e-10 * (1.0 + left.abs().max(right.abs()))
        }
        (Err(left), Err(right)) => left == right,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn x() -> Expr {
        Expr::Var("x".into())
    }

    fn empty_env() -> Env {
        Env::new()
    }

    #[test]
    fn computes_removable_limits_with_taylor_jets() {
        let sin_over_x = div(
            Expr::Unary(&crate::types::unary_exp::sin_unary::Sin, Box::new(x())),
            x(),
        );
        assert_eq!(
            sin_over_x.limit("x", Target::Finite(0.0), &empty_env()),
            Ok(1.0)
        );

        let one_minus_cos = add(
            Expr::Num(1.0),
            neg(Expr::Unary(
                &crate::types::unary_exp::cos_unary::Cos,
                Box::new(x()),
            )),
        );
        let denominator = pow(x(), Expr::Num(2.0));
        assert_eq!(
            div(one_minus_cos, denominator).limit("x", Target::Finite(0.0), &empty_env()),
            Ok(0.5)
        );
    }

    #[test]
    fn computes_finite_and_infinite_limits() {
        let rational = div(
            add(pow(x(), Expr::Num(2.0)), Expr::Num(-1.0)),
            add(x(), Expr::Num(-1.0)),
        );
        assert_eq!(
            rational.limit("x", Target::Finite(1.0), &empty_env()),
            Ok(2.0)
        );

        let ratio_at_infinity = div(x(), add(x(), Expr::Num(1.0)));
        assert_eq!(
            ratio_at_infinity.limit("x", Target::PosInf, &empty_env()),
            Ok(1.0)
        );

        let exponential = Expr::Unary(&Exp, Box::new(neg(x())));
        assert_eq!(
            exponential.limit("x", Target::PosInf, &empty_env()),
            Ok(0.0)
        );

        let standard_infinite_power = pow(add(Expr::Num(1.0), div(Expr::Num(1.0), x())), x());
        assert!(
            (standard_infinite_power
                .limit("x", Target::PosInf, &empty_env())
                .unwrap()
                - std::f64::consts::E)
                .abs()
                < 1e-10
        );

        let standard_finite_power = pow(add(Expr::Num(1.0), x()), div(Expr::Num(1.0), x()));
        assert!(
            (standard_finite_power
                .limit("x", Target::Finite(0.0), &empty_env())
                .unwrap()
                - std::f64::consts::E)
                .abs()
                < 1e-10
        );

        assert_eq!(
            pow(x(), Expr::Num(6.0)).limit("x", Target::PosInf, &empty_env()),
            Err(LimitError::DivergesPosInf)
        );

        assert_eq!(
            pow(x(), Expr::Num(2.0)).limit("x", Target::NegInf, &empty_env()),
            Err(LimitError::DivergesPosInf)
        );

        let absolute = Expr::Unary(&crate::types::unary_exp::abs_unary::Abs, Box::new(x()));
        assert_eq!(
            absolute.limit("x", Target::Finite(0.0), &empty_env()),
            Ok(0.0)
        );

        let logarithm = Expr::Unary(&Ln, Box::new(x()));
        assert_eq!(
            logarithm.limit("x", Target::PosInf, &empty_env()),
            Err(LimitError::DivergesPosInf)
        );
    }

    #[test]
    fn reports_nonexistent_or_infinite_limits() {
        let reciprocal = div(Expr::Num(1.0), x());
        assert_eq!(
            reciprocal.limit("x", Target::Finite(0.0), &empty_env()),
            Err(LimitError::NoLimit)
        );

        let reciprocal_square = div(Expr::Num(1.0), pow(x(), Expr::Num(2.0)));
        assert_eq!(
            reciprocal_square.limit("x", Target::Finite(0.0), &empty_env()),
            Err(LimitError::DivergesPosInf)
        );

        let sine_at_infinity = Expr::Unary(&crate::types::unary_exp::sin_unary::Sin, Box::new(x()));
        assert_eq!(
            sine_at_infinity.limit("x", Target::PosInf, &empty_env()),
            Err(LimitError::NoLimit)
        );

        let tangent_at_pole = Expr::Unary(&crate::types::unary_exp::tan_unary::Tan, Box::new(x()));
        assert_eq!(
            tangent_at_pole.limit(
                "x",
                Target::Finite(std::f64::consts::FRAC_PI_2),
                &empty_env()
            ),
            Err(LimitError::NoLimit)
        );
    }

    #[test]
    fn unary_functions_have_consistent_derivatives_and_primitives() {
        let tangent = Expr::Unary(&crate::types::unary_exp::tan_unary::Tan, Box::new(x()));
        let derivative = tangent.derive("x");
        let primitive = tangent.primitive("x").unwrap();
        let env = HashMap::from([("x".to_string(), 0.3)]);
        let expected = 0.3_f64.tan();
        assert!((derivative.eval(&env).unwrap() - 1.0 / 0.3_f64.cos().powi(2)).abs() < 1e-10);
        assert!((primitive.derive("x").eval(&env).unwrap() - expected).abs() < 1e-10);
    }

    #[test]
    fn simplification_preserves_undefined_domains() {
        let env = HashMap::from([("x".to_string(), 0.0)]);
        assert_eq!(
            div(Expr::Num(0.0), x()).simplify().eval(&env),
            Err(MathError::DivisionByZero)
        );

        let undefined_log = Expr::Unary(&Ln, Box::new(Expr::Num(-1.0)));
        assert!(matches!(
            mul(Expr::Num(0.0), undefined_log)
                .simplify()
                .eval(&empty_env()),
            Err(MathError::Domain { func: "ln", .. })
        ));
    }
}
