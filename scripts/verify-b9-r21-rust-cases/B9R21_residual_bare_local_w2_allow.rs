#![allow(unused)]
struct P112 { a: i64, b: i64 }
impl P112 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
}
struct Wn112<'a> { r: &'a mut P112, s: &'a mut P112 }
struct W2112<'a> { inner: Wn112<'a>, r: &'a mut P112, s: &'a mut P112 }
struct SA112<'a> { arr: [W2112<'a>; 2], w: W2112<'a> }
struct O112<'a> { w: Wn112<'a> }
fn take_wn(x: &mut Wn112) -> i64 { x.r.bump(1) }
fn take_val(x: Wn112) -> i64 { x.r.a }
fn main() { let mut r1=P112{a:10,b:11}; let mut r2=P112{a:20,b:21}; let mut r3=P112{a:30,b:31}; let mut r4=P112{a:40,b:41}; let mut r5=P112{a:50,b:51}; let mut r6=P112{a:60,b:61}; let mut r7=P112{a:70,b:71}; let mut r8=P112{a:80,b:81}; let mut r9=P112{a:90,b:91}; let mut r10=P112{a:100,b:101}; let mut r11=P112{a:110,b:111}; let mut r12=P112{a:120,b:121}; let mut r13=P112{a:130,b:131}; let mut r14=P112{a:140,b:141}; let mut r15=P112{a:150,b:151}; let mut r16=P112{a:160,b:161}; let mut r17=P112{a:170,b:171}; let mut r18=P112{a:180,b:181}; let mut r19=P112{a:190,b:191}; let mut r20=P112{a:200,b:201}; let mut r21=P112{a:210,b:211}; let mut r22=P112{a:220,b:221}; let mut r23=P112{a:230,b:231}; let mut r24=P112{a:240,b:241}; let mut r25=P112{a:250,b:251}; let mut r26=P112{a:260,b:261}; let mut r27=P112{a:270,b:271}; let mut r28=P112{a:280,b:281}; let mut sa=SA112{arr:[W2112{inner:Wn112{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2112{inner:Wn112{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2112{inner:Wn112{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12}}; let w2=W2112{inner:Wn112{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}; let h:W2112=w2; let z=h.inner.r.bump(1); let y=w2.inner.r.bump(1); }
