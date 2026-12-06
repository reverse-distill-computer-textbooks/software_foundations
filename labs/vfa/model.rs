use std::collections::BTreeMap;
fn insert(x: u8, xs: &[u8]) -> Vec<u8> {
    match xs.split_first() {
        Some((&head,tail)) if head<x => {
            let mut out=vec![head];
            out.extend(insert(x,tail));
            out
        }
        _ => std::iter::once(x).chain(xs.iter().copied()).collect(),
    }
}
fn insertion_sort(xs: &[u8])->Vec<u8> {
    xs.split_first().map_or_else(Vec::new, |(&x,tail)| insert(x,&insertion_sort(tail)))
}
fn counts(xs: &[u8])->BTreeMap<u8,usize> {
    let mut result=BTreeMap::new();
    for &x in xs {*result.entry(x).or_default()+=1;}
    result
}
fn main() {
    let mut tested=0;
    for len in 0..=5 {
        for mut encoding in 0..3_u32.pow(len) {
            let xs: Vec<_>=(0..len).map(|_| {
                let digit=(encoding%3) as u8;
                encoding/=3;
                digit
            }).collect();
            let result=insertion_sort(&xs);
            assert!(result.windows(2).all(|w| w[0]<=w[1]));
            assert_eq!(counts(&result),counts(&xs));
            tested+=1;
        }
    }
    assert_eq!(tested,364);
    assert_eq!(insertion_sort(&[2,0,2,1]),vec![0,1,2,2]);
    println!("Sortedness and bag preservation passed on {tested} finite lists.");
}
