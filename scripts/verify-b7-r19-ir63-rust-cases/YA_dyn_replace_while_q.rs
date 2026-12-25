struct SV<'a> { v: Vec<&'a mut i64> }
fn main() { let mut z1: i64 = 1; let mut z2: i64 = 2; let flag: bool = true; let mut idx: usize = 0; if flag { idx = 1; } let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); sv.v.push(&mut z2); let q = &mut *sv.v[idx]; let nv: Vec<&mut i64> = Vec::new(); sv.v = nv; *q = 7; }
