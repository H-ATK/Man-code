struct SV<'a> { v: Vec<&'a mut i64> }
fn main() { let mut z1 = 1; let mut v: Vec<&mut i64> = Vec::new(); v.push(&mut z1); let mut r: &mut Vec<&mut i64> = &mut v; let rr: &mut &mut Vec<&mut i64> = &mut r; let _ = rr; }
