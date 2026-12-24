struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct W<'a> { r: &'a mut i64 }
fn main() { let mut x=1; let mut z=3; let mut r: &mut i64 = &mut x; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z); sv.v[0] = r; let q: &mut i64 = &mut *sv.v[0]; x = 5; *q = 6; }
