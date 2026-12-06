use std::collections::BTreeMap;

type Heap = BTreeMap<u32, u32>;

fn framed_write(owned: &Heap, frame: &Heap, target: u32, value: u32) -> Result<Heap, &'static str> {
    if owned.keys().any(|k| frame.contains_key(k)) {
        return Err("overlapping heaps");
    }
    if !owned.contains_key(&target) {
        return Err("unowned address");
    }
    let mut result = owned.clone();
    result.insert(target, value);
    result.extend(frame.iter().map(|(&k, &v)| (k, v)));
    Ok(result)
}

fn main() {
    let result = framed_write(&Heap::from([(7, 3)]), &Heap::from([(12, 8)]), 7, 4).unwrap();
    let printed = result.iter().map(|(k,v)| format!("{k}={v}")).collect::<Vec<_>>();
    println!("{}", printed.join(" "));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_and_locality() {
        let mut exercised = 0;
        for mut marks in 0..3_u32.pow(4) {
            let (mut owned, mut frame) = (Heap::new(), Heap::new());
            for i in 0..4 {
                match marks % 3 {
                    1 => { owned.insert(i, i + 10); }
                    2 => { frame.insert(i, i + 20); }
                    _ => {}
                }
                marks /= 3;
            }
            for &target in owned.keys() {
                let result = framed_write(&owned, &frame, target, 99).unwrap();
                let mut old = owned.clone();
                old.extend(frame.clone());
                old.insert(target, 99);
                assert_eq!(result, old);
                assert_eq!(owned[&target], target + 10);
                assert!(frame.iter().all(|(k,v)| result.get(k) == Some(v)));
                exercised += 1;
            }
        }
        assert_eq!(exercised, 108);
    }

    #[test]
    fn negative_exclusive_checks() {
        let owned = Heap::from([(1, 0)]);
        assert_eq!(framed_write(&owned, &owned, 1, 2), Err("overlapping heaps"));
        let frame = Heap::from([(2, 0)]);
        assert_eq!(framed_write(&owned, &frame, 2, 2), Err("unowned address"));
    }
}
