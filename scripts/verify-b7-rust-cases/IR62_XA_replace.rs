struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SR<'a> { v: Vec<&'a i64> }
struct WR<'a> { r: &'a mut i64 }
struct Inner<'a> { v: Vec<&'a mut i64>, x: i64 }
struct Outer<'a> { i: Inner<'a> }
fn g(_r: &mut i64) -> i64 { 0 }
fn main() { let mut z1=3; let mut z2=4; let mut sb: SV = SV{v:Vec::new()}; sb.v.push(&mut z2); let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); let q = &mut *sv.v[0]; sv.v = sb.v; *q = 7; }
