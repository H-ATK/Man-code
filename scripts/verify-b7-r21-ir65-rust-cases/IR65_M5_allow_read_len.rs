struct Inner<'a> { v: Vec<&'a mut i64>, x: i64 }
struct Outer<'a> { i: Inner<'a> }
struct SV<'a> { v: Vec<&'a mut i64> }
fn f<'a>(o: &mut Outer<'a>) { let q = &mut *o.i.v[0]; let n = o.i.v.len(); *q = 7; let _ = n; }
fn main() { let mut z1 = 1; let mut o: Outer = Outer{i:Inner{v:Vec::new(),x:0}}; o.i.v.push(&mut z1); f(&mut o); }
