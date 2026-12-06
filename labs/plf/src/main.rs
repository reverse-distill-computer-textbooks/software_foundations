//! A small Nat/Bool fragment, not a full STLC implementation.
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
enum Expr {
    Nat(u64),
    Bool(bool),
    Var(&'static str),
    Add(Box<Expr>, Box<Expr>),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
}
use Expr::*;
type Values = BTreeMap<&'static str, Expr>;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ty {
    Nat,
    Bool,
}

fn add(x: Expr, y: Expr) -> Expr {
    Add(Box::new(x), Box::new(y))
}

fn choose(c: Expr, x: Expr, y: Expr) -> Expr {
    If(Box::new(c), Box::new(x), Box::new(y))
}

fn infer(t: &Expr, env: &BTreeMap<&'static str, Ty>) -> Option<Ty> {
    match t {
        Nat(_) => Some(Ty::Nat),
        Bool(_) => Some(Ty::Bool),
        Var(k) => env.get(k).copied(),
        Add(x, y) if infer(x, env) == Some(Ty::Nat) && infer(y, env) == Some(Ty::Nat) => {
            Some(Ty::Nat)
        }
        If(c, x, y) if infer(c, env) == Some(Ty::Bool) => {
            let a = infer(x, env);
            if a == infer(y, env) { a } else { None }
        }
        _ => None,
    }
}

fn step(t: &Expr, env: &Values) -> Result<Option<Expr>, &'static str> {
    match t {
        Nat(_) | Bool(_) => Ok(None),
        Var(k) => env.get(k).cloned().map(Some).ok_or("unknown variable"),
        Add(x, y) => match (&**x, &**y) {
            (Nat(a), Nat(b)) => a.checked_add(*b).map(Nat).map(Some).ok_or("overflow"),
            (Nat(_), _) => step(y, env)?.map(|z| add((**x).clone(), z)).map(Some).ok_or("stuck"),
            _ => step(x, env)?.map(|z| add(z, (**y).clone())).map(Some).ok_or("stuck"),
        },
        If(c, x, y) => match &**c {
            Bool(g) => Ok(Some(if *g { (**x).clone() } else { (**y).clone() })),
            _ => step(c, env)?
                .map(|z| choose(z, (**x).clone(), (**y).clone()))
                .map(Some)
                .ok_or("stuck"),
        },
    }
}

fn evaluate(mut t: Expr, env: &Values) -> Result<Expr, &'static str> {
    while let Some(next) = step(&t, env)? {
        t = next;
    }
    Ok(t)
}

fn specialize(t: &Expr, env: &Values) -> Expr {
    match t {
        Nat(_) | Bool(_) => t.clone(),
        Var(k) => env.get(k).cloned().unwrap_or_else(|| t.clone()),
        Add(x, y) => {
            let (a, b) = (specialize(x, env), specialize(y, env));
            if let (Nat(m), Nat(n)) = (&a, &b) {
                if let Some(sum) = m.checked_add(*n) {
                    return Nat(sum);
                }
            }
            add(a, b)
        }
        If(c, x, y) => match specialize(c, env) {
            Bool(g) => specialize(if g { x } else { y }, env),
            c => choose(c, specialize(x, env), specialize(y, env)),
        },
    }
}

fn demo() -> Expr {
    choose(Var("fast"), add(Var("offset"), Nat(2)), add(Var("offset"), Var("x")))
}

fn main() {
    let term = demo();
    assert_eq!(infer(&term, &BTreeMap::from([("fast", Ty::Bool), ("offset", Ty::Nat), ("x", Ty::Nat)])), Some(Ty::Nat));
    let residual = specialize(&term, &BTreeMap::from([("offset", Nat(10))]));
    for fast in [true, false] {
        let result = evaluate(residual.clone(), &BTreeMap::from([("fast", Bool(fast)), ("x", Nat(7))]));
        match result {
            Ok(Nat(value)) => println!("{value}"),
            _ => unreachable!("demo result must be numeric"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_steps_preserve_type() {
        let mut term = choose(Bool(true), add(Nat(5), Nat(6)), Nat(0));
        loop {
            assert_eq!(infer(&term, &BTreeMap::new()), Some(Ty::Nat));
            match step(&term, &BTreeMap::new()).unwrap() {
                Some(next) => term = next,
                None => break,
            }
        }
        assert_eq!(term, Nat(11));
    }

    #[test]
    fn stuck_is_not_a_value() {
        let bad = add(Bool(true), Nat(1));
        assert_eq!(infer(&bad, &BTreeMap::new()), None);
        assert_eq!(step(&bad, &BTreeMap::new()), Err("stuck"));
    }

    #[test]
    fn compare_specialization_across_input_grid() {
        let source = demo();
        let residual = specialize(&source, &BTreeMap::from([("offset", Nat(10))]));
        for fast in [true, false] {
            for x in 0..20 {
                let mut env = BTreeMap::from([("fast", Bool(fast)), ("x", Nat(x))]);
                let a = evaluate(residual.clone(), &env);
                env.insert("offset", Nat(10));
                assert_eq!(a, evaluate(source.clone(), &env));
            }
        }
    }
}
