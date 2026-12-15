use std::fmt::{self, Display};

#[derive(Debug, Clone, PartialEq)]
pub enum LimitError {
    /// Le développement de Taylor ne permet pas de départager les ordres d'annulation.
    ZeroDivZeroOrderExceeded,
    /// La limite diverge vers `+∞`.
    DivergesPosInf,
    /// La limite diverge vers `-∞`.
    DivergesNegInf,
    /// Les deux limites latérales diffèrent ou la fonction oscille.
    NoLimit,
    /// L'expression n'est pas définie dans le voisinage considéré.
    UndefinedDomain,
    /// La forme asymptotique ne peut pas être développée par les opérations prises en charge.
    UnsupportedInfinityVar,
    /// Une variable autre que celle de la limite n'a pas de valeur dans l'environnement.
    UnknownVariable(String),
}

impl Display for LimitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDivZeroOrderExceeded => {
                write!(
                    f,
                    "ordre de développement insuffisant pour lever l'indétermination"
                )
            }
            Self::DivergesPosInf => write!(f, "la limite diverge vers +∞"),
            Self::DivergesNegInf => write!(f, "la limite diverge vers -∞"),
            Self::NoLimit => write!(f, "la limite n'existe pas"),
            Self::UndefinedDomain => write!(f, "expression non définie dans le voisinage"),
            Self::UnsupportedInfinityVar => {
                write!(f, "forme asymptotique non prise en charge")
            }
            Self::UnknownVariable(name) => write!(f, "variable inconnue : {name}"),
        }
    }
}

impl std::error::Error for LimitError {}
