mod trace_test;

#[cfg(test)]
mod tests {
    use crate::trace::derive::{derive_traced};
    use crate::Rule;
    use std::collections::HashMap;
    use soucou_app_lib::types::expression::{mul, Expr, div, add, pow};
    use soucou_app_lib::types::unary_exp::sin_unary::Sin;

    fn x() -> Expr { Expr::Var("x".into()) }

    #[test]
    fn trace_et_calcul_direct_concordent() {
        let cas = vec![
            mul(x(), Expr::Unary(&Sin, Box::new(x()))),
            div(Expr::Num(1.0), add(x(), Expr::Num(2.0))),
            pow(x(), x()),
        ];
        let env = HashMap::from([("x".to_string(), 1.3)]);
        for e in cas {
            let (traced, _) = derive_traced(&e, "x");
            let attendu = e.derive("x").eval(&env).unwrap();
            assert!((traced.eval(&env).unwrap() - attendu).abs() < 1e-9);
        }
    }


    #[test]
    fn trace_x_sin_x() {
        let e = mul(x(), Expr::Unary(&Sin, Box::new(x())));
        let (_, tr) = derive_traced(&e, "x");
        assert_eq!(tr.steps.len(), 4);
        assert_eq!(tr.steps[0].rule, Rule::Product);
        assert_eq!(tr.steps[1].rule, Rule::Identity);
        assert_eq!(tr.steps[2].rule, Rule::Chain);
        assert_eq!(tr.steps[3].rule, Rule::Identity);
    }
}