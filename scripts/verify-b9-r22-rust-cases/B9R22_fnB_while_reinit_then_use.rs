#![allow(unused)]
struct P113 { a: i64, b: i64 }
impl P113 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
}
struct Wn113<'a> { r: &'a mut P113, s: &'a mut P113 }
struct W2113<'a> { inner: Wn113<'a>, r: &'a mut P113, s: &'a mut P113 }
struct O113<'a> { w: W2113<'a> }
struct OW113<'a> { w: Wn113<'a> }
struct SA113<'a> { arr: [W2113<'a>; 2], w: W2113<'a> }
struct SP113<'a> { a: &'a mut i64, b: &'a mut i64 }
fn take_w2(x: W2113) -> i64 { x.inner.r.a }
fn take_wn(x: Wn113) -> i64 { x.r.a }
fn main() { let mut r1=P113{a:10,b:11}; let mut r2=P113{a:20,b:21}; let mut r3=P113{a:30,b:31}; let mut r4=P113{a:40,b:41}; let mut r5=P113{a:50,b:51}; let mut r6=P113{a:60,b:61}; let mut r7=P113{a:70,b:71}; let mut r8=P113{a:80,b:81}; let mut r9=P113{a:90,b:91}; let mut r10=P113{a:100,b:101}; let mut r11=P113{a:110,b:111}; let mut r12=P113{a:120,b:121}; let mut r13=P113{a:130,b:131}; let mut r14=P113{a:140,b:141}; let mut r15=P113{a:150,b:151}; let mut r16=P113{a:160,b:161}; let mut r17=P113{a:170,b:171}; let mut r18=P113{a:180,b:181}; let mut r19=P113{a:190,b:191}; let mut r20=P113{a:200,b:201}; let mut r21=P113{a:210,b:211}; let mut r22=P113{a:220,b:221}; let mut r23=P113{a:230,b:231}; let mut r24=P113{a:240,b:241}; let mut r25=P113{a:250,b:251}; let mut r26=P113{a:260,b:261}; let mut r27=P113{a:270,b:271}; let mut r28=P113{a:280,b:281}; let mut r29=P113{a:290,b:291}; let mut r30=P113{a:300,b:301}; let mut za=1i64; let mut wb=2i64; let mut xc=3i64; let mut yd=4i64; let mut ze=5i64; let mut wf=6i64; let mut sa=SA113{arr:[W2113{inner:Wn113{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2113{inner:Wn113{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2113{inner:Wn113{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12}}; let mut w2=W2113{inner:Wn113{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}; let h:W2113=w2; let mut c=1i64; while c==1i64 { w2=W2113{inner:Wn113{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; c=0i64; } let z=w2.inner.r.bump(1); }
