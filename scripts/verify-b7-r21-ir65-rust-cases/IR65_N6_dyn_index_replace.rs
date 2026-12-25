struct Inner<'a> { v: Vec<&'a mut i64>, x: i64 }
struct Outer<'a> { i: Inner<'a> }
struct SV<'a> { v: Vec<&'a mut i64> }
fn f<'a>(o: &mut Outer<'a>, idx: usize) { let q = &mut *o.i.v[idx]; let nv: Vec<&'a mut i64> = Vec::new(); o.i.v = nv; *q = 7; }
fn main() { let mut z1 = 1; let mut o: Outer = Outer{i:Inner{v:Vec::new(),x:0}}; o.i.v.push(&mut z1); f(&mut o, 0); }
