#![allow(unused)]
struct P111 { a: i64, b: i64 }
impl P111 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn add_mut(&mut self, o: &mut P111) -> i64 { self.a += o.a; self.a }
}
struct Wn111<'a> { r: &'a mut P111, s: &'a mut P111 }
struct W2111<'a> { inner: Wn111<'a>, r: &'a mut P111, s: &'a mut P111 }
struct SA111<'a> { arr: [W2111<'a>; 2], arr2: [W2111<'a>; 2], w: W2111<'a> }
fn main() { let mut r1=P111{a:1,b:2}; let mut r2=P111{a:2,b:3}; let mut r3=P111{a:3,b:4}; let mut r4=P111{a:4,b:5}; let mut r5=P111{a:5,b:6}; let mut r6=P111{a:6,b:7}; let mut r7=P111{a:7,b:8}; let mut r8=P111{a:8,b:9}; let mut r9=P111{a:9,b:10}; let mut r10=P111{a:10,b:11}; let mut r11=P111{a:11,b:12}; let mut r12=P111{a:12,b:13}; let mut r13=P111{a:13,b:14}; let mut r14=P111{a:14,b:15}; let mut r15=P111{a:15,b:16}; let mut r16=P111{a:16,b:17}; let mut r17=P111{a:17,b:18}; let mut r18=P111{a:18,b:19}; let mut r19=P111{a:19,b:20}; let mut r20=P111{a:20,b:21}; let sa=SA111{arr:[W2111{inner:Wn111{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2111{inner:Wn111{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],arr2:[W2111{inner:Wn111{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12},W2111{inner:Wn111{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}],w:W2111{inner:Wn111{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}}; let x:&mut P111=&mut *sa.arr[0].inner.r; sa.arr2[0].inner.s.a=5i64; let y=x.a; }
