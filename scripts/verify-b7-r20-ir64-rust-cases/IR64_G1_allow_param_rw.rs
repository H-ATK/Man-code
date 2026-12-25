struct SV<'a> { v: Vec<&'a mut i64> }
fn f(v: &mut Vec<&mut i64>) { let q = &mut *v[0]; *q = 7; let t = *q; let _ = t; }
fn main() { let mut z1 = 1; let mut v: Vec<&mut i64> = Vec::new(); v.push(&mut z1); f(&mut v); }
