struct SV<'a> { v: Vec<&'a mut i64> }
fn main() { let mut z1: i64=3; let mut z2: i64=4; let flag: bool=true; if flag { return; } let mut sv: SV=SV{v:Vec::new()}; sv.v.push(&mut z1); sv.v.push(&mut z2); let q=&mut *sv.v[0]; z2=6; *q=7; }
