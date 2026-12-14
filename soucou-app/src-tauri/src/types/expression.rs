pub trait UnaryFn: Sync {
    fn name(&self) -> &'static str;
    fn eval(&self, x: f64) -> f64;
    fn derivative(&self, u: &Expr) -> Expr;
    fn antiderivative(&self, u: &Expr) -> Expr;
    fn latex(&self, arg: &str) -> String;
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
