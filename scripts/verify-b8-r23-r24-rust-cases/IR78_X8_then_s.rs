#![allow(unused)]
struct Pair { a: i64, b: i64 }
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct W24<'a> { r: &'a mut P21, s: &'a mut P21, k: i64 }
struct W23<'a> { r: &'a mut Pair, s: &'a mut Pair }
struct W22<'a> { r: &'a mut Pair, s: &'a mut Pair }
fn f23(a: i64, b: i64) -> i64 { a + b }
fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let vv=v[0].r.bump(p.b); let yy=v[0].s.b; }
