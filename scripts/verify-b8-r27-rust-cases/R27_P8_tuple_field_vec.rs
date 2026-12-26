#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn bump0(&mut self) -> i64 { self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct W24<'a> { r: &'a mut P21, s: &'a mut P21, k: i64 }
struct OV<'a> { v: Vec<W24<'a>>, k: i64 }
struct OT<'a> { v: Vec<W24<'a>> }
struct OI<'a> { inner: OT<'a> }
fn f23(a: i64, b: i64) -> i64 { a + b }
fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut t=(OT{v:Vec::new()},5); t.0.v.push(W24{r:&mut p,s:&mut q,k:7}); let x=t.0.v[0].r.b + p.b; }
