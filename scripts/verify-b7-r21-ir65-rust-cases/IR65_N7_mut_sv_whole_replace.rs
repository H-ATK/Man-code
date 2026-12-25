struct Inner<'a> { v: Vec<&'a mut i64>, x: i64 }
struct Outer<'a> { i: Inner<'a> }
struct SV<'a> { v: Vec<&'a mut i64> }
fn f<'a>(sv: &mut SV<'a>) { let q = &mut *sv.v[0]; let nv: Vec<&'a mut i64> = Vec::new(); *sv = SV{v:nv}; *q = 7; }
fn main() { let mut z1 = 1; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); f(&mut sv); }
