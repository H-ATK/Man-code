#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct O21 { i: i64 }
struct W24<'a> { r: &'a mut P21, s: &'a mut P21 }
struct SA<'a> { arr: [W24<'a>; 2], arr2: [W24<'a>; 2], w: W24<'a> }
fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut p2=P21{a:5,b:6}; let mut q2=P21{a:7,b:8}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p2,s:&mut q2}); let o=W24{r:&mut p,s:&mut q}; let mut t=0i64; for i in 0..3 { t += v[0].r.bump(p.b); } let w=o.s.a; }
