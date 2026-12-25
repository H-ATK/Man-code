struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SR<'a> { v: Vec<&'a i64> }
struct WR<'a> { r: &'a mut i64 }
struct Inner<'a> { v: Vec<&'a mut i64>, x: i64 }
struct Outer<'a> { i: Inner<'a> }
fn g(_r: &mut i64) -> i64 { 0 }
fn main() { let mut z1=3; let mut w: Vec<&mut i64> = Vec::new(); w.push(&mut z1); let mut v: Vec<&mut i64> = Vec::new(); v.extend(&w); *v[0] = 7; let t = *w[0]; let _ = t; }
