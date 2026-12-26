#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct W24<'a> { r: &'a mut P21, s: &'a mut P21 }
struct O21 { i: i64 }
struct SA<'a> { arr: [W24<'a>; 2], arr2: [W24<'a>; 2], w: W24<'a> }
fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut r=P21{a:5,b:6}; let mut s=P21{a:7,b:8}; let mut p3=P21{a:11,b:12}; let mut q3=P21{a:13,b:14}; let mut p4=P21{a:21,b:22}; let mut q4=P21{a:23,b:24}; let mut p5=P21{a:31,b:32}; let mut q5=P21{a:33,b:34}; let sa=SA{arr:[W24{r:&mut p,s:&mut q},W24{r:&mut r,s:&mut s}],arr2:[W24{r:&mut p4,s:&mut q4},W24{r:&mut p5,s:&mut q5}],w:W24{r:&mut p3,s:&mut q3}}; let z=sa.arr2[0].r.add_mut(&mut *sa.arr2[1].r); }
