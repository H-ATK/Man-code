#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct O21 { i: i64 }
struct WI<'a> { r: &'a mut P21, s: &'a mut P21 }
struct W24<'a> { r: &'a mut P21, s: &'a mut P21, inner: WI<'a> }
struct SA<'a> { arr: [W24<'a>; 2], arr2: [W24<'a>; 2], w: W24<'a> }
fn main() { let mut p1=P21{a:1,b:2}; let mut p2=P21{a:2,b:3}; let mut p3=P21{a:3,b:4}; let mut p4=P21{a:4,b:5}; let mut p5=P21{a:5,b:6}; let mut p6=P21{a:6,b:7}; let mut p7=P21{a:7,b:8}; let mut p8=P21{a:8,b:9}; let mut p9=P21{a:9,b:10}; let mut p10=P21{a:10,b:11}; let mut p11=P21{a:11,b:12}; let mut p12=P21{a:12,b:13}; let mut p13=P21{a:13,b:14}; let mut p14=P21{a:14,b:15}; let mut p15=P21{a:15,b:16}; let mut p16=P21{a:16,b:17}; let mut p17=P21{a:17,b:18}; let mut p18=P21{a:18,b:19}; let mut p19=P21{a:19,b:20}; let mut p20=P21{a:20,b:21}; let mut p21=P21{a:21,b:22}; let mut p22=P21{a:22,b:23}; let mut p23=P21{a:23,b:24}; let mut p24=P21{a:24,b:25}; let sa=SA{arr:[W24{r:&mut p1,s:&mut p2,inner:WI{r:&mut p3,s:&mut p4}},W24{r:&mut p5,s:&mut p6,inner:WI{r:&mut p7,s:&mut p8}}],arr2:[W24{r:&mut p9,s:&mut p10,inner:WI{r:&mut p11,s:&mut p12}},W24{r:&mut p13,s:&mut p14,inner:WI{r:&mut p15,s:&mut p16}}],w:W24{r:&mut p17,s:&mut p18,inner:WI{r:&mut p21,s:&mut p22}}}; let z=sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].inner.r); }
