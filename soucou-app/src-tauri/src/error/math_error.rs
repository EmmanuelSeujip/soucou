use std::fmt::{self, Debug, Display};
#[derive(Debug, Clone, PartialEq)]
pub enum MathError {
    UnknownVariable(String),
    DivisionByZero,
    Domain { func: &'static str, value: f64 },
    NotFinite,
    Unsupported(String),
}

impl Display for MathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownVariable(v) => write!(f, "variable inconnue : {v}"),
            Self::DivisionByZero => write!(f, "division par zéro"),
            Self::Domain { func, value } => write!(f, "{func} n'est pas définie en {value}"),
            Self::NotFinite => write!(f, "résultat non fini (débordement ou valeur indéfinie)"),
            Self::Unsupported(what) => write!(f, "non supporté : {what}"),
        }
    }
}

impl std::error::Error for MathError {}
