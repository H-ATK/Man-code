struct SV<'a> { v: Vec<&'a mut i64> }
fn f(v: &mut Vec<&mut i64>, idx: usize) { let mut y = 5; let q = &mut *v[idx]; v.push(&mut y); *q = 7; }
fn main() { let mut z1 = 1; let mut v: Vec<&mut i64> = Vec::new(); v.push(&mut z1); f(&mut v, 0); }
