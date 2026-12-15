// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use soucou_app_lib::types::expression::Expr;

mod trace;
mod test;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    Constant,       // (c)' = 0
    Identity,       // (x)' = 1
    Negation,       // (−u)' = −u'
    Sum,            // (u+v)' = u'+v'
    ConstantFactor, // (c·u)' = c·u'   et   (u/c)' = u'/c
    Product,        // (uv)' = u'v + uv'
    Quotient,       // (u/v)' = (u'v − uv')/v²
    PowerConst,     // (u^n)' = n·u^(n−1)·u'
    PowerGeneral,   // (u^v)' = u^v·(v'·ln u + v·u'/u)
    Chain,          // (f(u))' = f'(u)·u'
}

#[derive(Clone)]
pub struct Step {
    pub rule: Rule,
    pub depth: usize,
    pub input: Expr,  // sous-expression traitée
    pub result: Expr, // sa dérivée brute (non simplifiée)
}

/// Reçoit les événements pendant le calcul.
pub trait Observer {
    fn enter(&mut self, rule: Rule, input: &Expr) -> usize;
    fn exit(&mut self, id: usize, result: &Expr);
}

/// Calcul direct : aucun enregistrement, aucune copie.
pub struct NoTrace;
impl Observer for NoTrace {
    fn enter(&mut self, _: Rule, _: &Expr) -> usize { 0 }
    fn exit(&mut self, _: usize, _: &Expr) {}
}

/// Calcul avec trace : les étapes sont rangées dans l'ordre de visite (pré-ordre).
#[derive(Default)]
pub struct Trace {
    pub steps: Vec<Step>,
    depth: usize,
}

impl Observer for Trace {
    fn enter(&mut self, rule: Rule, input: &Expr) -> usize {
        self.steps.push(Step {
            rule,
            depth: self.depth,
            input: input.clone(),
            result: Expr::Num(0.0), // remplacé dans exit
        });
        self.depth += 1;
        self.steps.len() - 1
    }
    fn exit(&mut self, id: usize, result: &Expr) {
        self.depth -= 1;
        self.steps[id].result = result.clone();
    }
}
fn main() {
    soucou_app_lib::run()
}
