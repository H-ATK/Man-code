struct SV<'a> { v: Vec<&'a mut i64> }
fn f<'a>(r: &mut Vec<&'a mut i64>, y: &'a mut i64) { r.push(y); }
fn main() { let mut z1 = 1; let mut v: Vec<&mut i64> = Vec::new(); f(&mut v, &mut z1); }
