#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct O21 { i: i64 }
struct W24<'a> { r: &'a mut P21, s: &'a mut P21 }
struct SA<'a> { arr: [W24<'a>; 2], arr2: [W24<'a>; 2], w: W24<'a> }
fn main() { let mut p1=P21{a:1,b:2}; let mut p2=P21{a:3,b:4}; let mut p3=P21{a:5,b:6}; let mut p4=P21{a:7,b:8}; let mut p5=P21{a:9,b:10}; let mut p6=P21{a:11,b:12}; let mut p7=P21{a:13,b:14}; let mut p8=P21{a:15,b:16}; let mut p9=P21{a:17,b:18}; let mut p10=P21{a:19,b:20}; let sa=SA{arr:[W24{r:&mut p1,s:&mut p2},W24{r:&mut p3,s:&mut p4}],arr2:[W24{r:&mut p5,s:&mut p6},W24{r:&mut p7,s:&mut p8}],w:W24{r:&mut p9,s:&mut p10}}; let z=sa.arr[0].r.add_mut(&mut *sa.arr2[0].r); }
