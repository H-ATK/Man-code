struct SV<'a> { v: Vec<&'a mut i64> }
fn main() { let mut z1: i64 = 1; let mut z2: i64 = 2; let idx: usize = 0; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); sv.v.push(&mut z2); let q = &mut *sv.v[idx]; z2 = 6; *q = 7; }
