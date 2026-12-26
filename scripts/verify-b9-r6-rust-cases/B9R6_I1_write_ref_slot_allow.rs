#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct W24<'a> { r: &'a mut P21, s: &'a mut P21, k: i64 }
fn main() { let p=P21{a:1,b:2}; let q=P21{a:3,b:4}; let mut s:&P21=&p; let sr:&mut &P21=&mut s; *sr = &q; }
