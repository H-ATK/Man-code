enum EV<'a> { A(&'a mut i64), B(&'a mut i64) }
enum ES<'a> { A(&'a i64), B(&'a i64) }
fn main() { let mut z2: i64 = 4; let e: EV = EV::B(&mut z2); let r: &mut i64 = match e { EV::A(q) => q, EV::B(q) => q }; z2 = 5; *r = 7; }
