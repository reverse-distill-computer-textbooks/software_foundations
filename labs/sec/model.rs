#[derive(Clone, Copy)]
enum Op { AddPublic(u32), AddPrivate(u32) }
fn run(program: &[Op], mut public: u32, mut private: u32) -> (u32,u32) {
    for &op in program {
        match op {
            Op::AddPublic(amount) => public+=amount,
            Op::AddPrivate(amount) => private+=amount,
        }
    }
    (public,private)
}
fn main() {
    let program=[Op::AddPublic(2),Op::AddPrivate(7),Op::AddPublic(3)];
    for p in 0..8 {for h1 in 0..8 {for h2 in 0..8 {
        let a=run(&program,p,h1);
        let b=run(&program,p,h2);
        assert_eq!((a.0,b.0),(p+5,p+5));
        assert_eq!((a.1,b.1),(h1+7,h2+7));
    }}}
    println!("512 finite public-equivalence cases passed.");
}
