enum EV<'a> { A(&'a mut i64), B(&'a mut i64) }
enum ES<'a> { A(&'a i64), B(&'a i64) }
fn main() { let mut z1: i64 = 3; let e: ES = ES::A(&z1); z1 = 5; let r: &i64 = match e { ES::A(q) => q, ES::B(q) => q }; let t = *r; let _ = t; }
