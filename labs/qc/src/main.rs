use std::collections::BTreeMap;

fn insertion_sort(xs: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(xs.len());
    for &x in xs {
        let mut i = out.len();
        out.push(x);
        while i > 0 && x < out[i - 1] {
            out[i] = out[i - 1];
            i -= 1;
        }
        out[i] = x;
    }
    out
}

fn mutant(xs: &[u8]) -> Vec<u8> {
    let mut out = insertion_sort(xs);
    out.dedup();
    out
}

fn ordered(xs: &[u8]) -> bool {
    xs.windows(2).all(|w| w[0] <= w[1])
}

fn counts(xs: &[u8]) -> BTreeMap<u8, usize> {
    let mut out = BTreeMap::new();
    for &x in xs {
        *out.entry(x).or_default() += 1;
    }
    out
}

fn contract(xs: &[u8], ys: &[u8]) -> bool {
    ordered(ys) && counts(xs) == counts(ys)
}

fn exact_lists(n: usize, prefix: &mut Vec<u8>, output: &mut Vec<Vec<u8>>) {
    if n == 0 {
        output.push(prefix.clone());
        return;
    }
    for x in 0..3 {
        prefix.push(x);
        exact_lists(n - 1, prefix, output);
        prefix.pop();
    }
}

fn corpus() -> Vec<Vec<u8>> {
    let mut output = Vec::new();
    for n in 0..=4 {
        exact_lists(n, &mut Vec::new(), &mut output);
    }
    output
}

fn fails(xs: &[u8]) -> bool {
    !contract(xs, &mutant(xs))
}

fn remove(xs: &[u8], i: usize) -> Vec<u8> {
    [&xs[..i], &xs[i + 1..]].concat()
}

fn shrink_deleting(mut xs: Vec<u8>) -> Option<Vec<u8>> {
    if !fails(&xs) {
        return None;
    }
    while let Some(next) = (0..xs.len()).map(|i| remove(&xs, i)).find(|ys| fails(ys)) {
        xs = next;
    }
    Some(xs)
}

fn joined(xs: &[u8]) -> String {
    xs.iter().map(u8::to_string).collect::<Vec<_>>().join(" ")
}

fn main() {
    let cases = corpus();
    assert!(cases.iter().all(|xs| contract(xs, &insertion_sort(xs))));
    println!("cases: {}", cases.len());
    println!(
        "first mutant failure: {}",
        joined(cases.iter().find(|xs| fails(xs)).unwrap())
    );
    println!(
        "deletion shrink: {}",
        joined(&shrink_deleting(vec![2, 1, 2, 0]).unwrap())
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_exhaustive_sort() {
        let cases = corpus();
        assert_eq!(cases.len(), 121);
        assert!(cases.iter().all(|xs| contract(xs, &insertion_sort(xs))));
    }

    #[test]
    fn weak_property_and_mutant() {
        let cases = corpus();
        assert!(cases.iter().all(|xs| ordered(&mutant(xs))));
        assert_eq!(cases.iter().find(|xs| fails(xs)).unwrap(), &[0, 0]);
        assert!(!contract(&[1, 2, 2], &[1, 1, 2]));
    }

    #[test]
    fn shrink_local_minimum_and_pass() {
        let out = shrink_deleting(vec![2, 1, 2, 0]).unwrap();
        assert_eq!(out, [2, 2]);
        assert!(fails(&out));
        assert!((0..out.len()).all(|i| !fails(&remove(&out, i))));
        assert_eq!(shrink_deleting(vec![2, 1, 0]), None);
    }
}
