use std::collections::BTreeSet;
type Node = (u8, Option<usize>);
fn traverse(nodes: &[Node], mut current: Option<usize>) -> (Vec<u8>,BTreeSet<usize>) {
    let (mut values,mut seen)=(Vec::new(),BTreeSet::new());
    while let Some(i)=current {
        assert!(i<nodes.len() && seen.insert(i));
        let (value,next)=nodes[i];
        values.push(value);
        current=next;
    }
    (values,seen)
}
fn reverse_in_place(values: &[u8]) -> Vec<u8> {
    let mut nodes: Vec<_>=values.iter().enumerate()
        .map(|(i,&v)|(v,(i+1<values.len()).then_some(i+1))).collect();
    let (mut prev,mut current)=(None,(!nodes.is_empty()).then_some(0));
    while let Some(i)=current {
        let (_,next)=nodes[i];
        nodes[i].1=prev;
        prev=Some(i);
        current=next;
        let (mut rp,p)=traverse(&nodes,prev);
        let (suffix,s)=traverse(&nodes,current);
        assert!(p.is_disjoint(&s));
        assert_eq!(p.len()+s.len(),nodes.len());
        rp.reverse();
        rp.extend(suffix);
        assert_eq!(rp.as_slice(),values);
    }
    let (result,owned)=traverse(&nodes,prev);
    assert_eq!(owned.len(),nodes.len());
    result
}
fn main() {
    let mut count=0;
    for n in 0..=5 {
        for mut k in 0..3_u32.pow(n) {
            let xs: Vec<_>=(0..n).map(|_| {let x=(k%3) as u8; k/=3; x}).collect();
            assert_eq!(reverse_in_place(&xs),xs.iter().copied().rev().collect::<Vec<_>>());
            count+=1;
        }
    }
    assert_eq!(count,364);
    println!("{count} list reversals checked for contents, disjointness, and coverage.");
}
