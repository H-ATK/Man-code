struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SR<'a> { v: Vec<&'a i64> }
struct WR<'a> { r: &'a mut i64 }
fn main() { let mut z2=4; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z2); let mut z1=3; let q: &mut i64 = &mut z1; sv.v[0] = q; *sv.v[0] = 6; *q = 7; }
