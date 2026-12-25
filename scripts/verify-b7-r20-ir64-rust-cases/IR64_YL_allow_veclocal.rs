struct SV<'a> { v: Vec<&'a mut i64> }
fn main() { let mut z1 = 1; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); let q = &mut *sv.v[0]; *q = 7; let t = *q; let _ = t; }
