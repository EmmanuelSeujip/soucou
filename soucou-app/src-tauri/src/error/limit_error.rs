#[derive(Debug, Clone, PartialEq)]
pub enum LimitError {
    ZeroDivZeroOrderExceeded, // Indétermination d'ordre >= ORDER
    DivergesPosInf,
    DivergesNegInf,
    UndefinedDomain,
    UnsupportedInfinityVar,
}