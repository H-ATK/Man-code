enum EV<'a> { A(&'a mut i64), B(&'a mut i64) }
enum ES<'a> { A(&'a i64), B(&'a i64) }
fn main() { let mut z1: i64 = 3; let mut z2: i64 = 4; let e: EV = EV::A(&mut z1); let r: &mut i64 = match e { EV::A(q) => q, EV::B(q) => q }; *r = 7; z2 = 6; }
