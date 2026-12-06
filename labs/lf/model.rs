fn double(n: u32) -> u32 { 2*n }
fn map_flag(bits: &[bool]) -> Vec<bool> { bits.iter().map(|&b| !b).collect() }
fn lookup_after_write(initial: &[(u32,u32)], key: u32, value: u32, query: u32) -> Option<u32> {
    if query==key {Some(value)} else {initial.iter().rev().find(|&&(k,_)|k==query).map(|&(_,v)|v)}
}
fn evolve(mut fuel: u32, mut remaining: u32, mut count: u32) -> Option<u32> {
    while fuel>0 {
        if remaining==0 {return Some(count);}
        remaining-=1;
        count+=1;
        fuel-=1;
    }
    None
}
fn main() {
    for n in 0..=64 {
        assert_eq!(double(n+1),double(n)+2);
        assert_eq!(evolve(n,n,0),None);
        assert_eq!(evolve(n+1,n,0),Some(n));
        assert_eq!(evolve(n+2,n,0),Some(n));
    }
    for bits in [&[][..], &[true], &[false,true,false]] {
        assert_eq!(map_flag(&map_flag(bits)).as_slice(),bits);
    }
    assert_eq!(lookup_after_write(&[(1,4),(2,5)],1,9,1),Some(9));
    assert_eq!(lookup_after_write(&[(1,4),(2,5)],1,9,2),Some(5));
    assert_eq!(lookup_after_write(&[],1,9,2),None);
    println!("Checks passed: doubling, involution, map updates, bounded evaluation.");
}
