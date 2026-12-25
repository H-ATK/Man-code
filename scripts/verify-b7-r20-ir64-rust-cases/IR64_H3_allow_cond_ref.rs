struct SV<'a> { v: Vec<&'a mut i64> }
fn main() { let flag = true; let mut z1 = 1; let mut z2 = 2; let mut r: &mut i64 = &mut z1; if flag { r = &mut z2; } let q = &mut *r; *q = 7; }
