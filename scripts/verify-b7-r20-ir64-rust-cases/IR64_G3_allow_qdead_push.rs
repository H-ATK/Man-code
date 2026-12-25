struct SV<'a> { v: Vec<&'a mut i64> }
fn f<'a>(v: &mut Vec<&'a mut i64>, y: &'a mut i64) { let q = &mut *v[0]; v.push(y); }
fn main() { let mut z1 = 1; let mut z2 = 2; let mut v: Vec<&mut i64> = Vec::new(); v.push(&mut z1); f(&mut v, &mut z2); }
