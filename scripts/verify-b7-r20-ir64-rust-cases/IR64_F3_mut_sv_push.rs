struct SV<'a> { v: Vec<&'a mut i64> }
fn f(sv: &mut SV) { let mut y = 5; let q = &mut *sv.v[0]; sv.v.push(&mut y); *q = 7; }
fn main() { let mut z1 = 1; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); f(&mut sv); }
