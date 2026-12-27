#![allow(unused)]
struct P115 { a: i64, b: i64 }
impl P115 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
}
struct Wn115<'a> { r: &'a mut P115, s: &'a mut P115 }
struct W2115<'a> { inner: Wn115<'a>, r: &'a mut P115, s: &'a mut P115 }
struct OW115<'a> { w: Wn115<'a> }
struct O2115<'a> { w: W2115<'a> }
struct SA115<'a> { arr: [W2115<'a>; 2], w: W2115<'a> }
fn take_w2(x: W2115) -> i64 { x.inner.r.a }
fn vget(v: &mut Vec<i64>) -> i64 { v[0] }
fn vset(v: &mut Vec<i64>, x: i64) { v[0] = x }
fn main(){let mut r1=P115{a:10,b:11}; let mut r2=P115{a:20,b:21}; let mut r3=P115{a:30,b:31}; let mut r4=P115{a:40,b:41}; let mut r5=P115{a:50,b:51}; let mut r6=P115{a:60,b:61}; let mut r7=P115{a:70,b:71}; let mut r8=P115{a:80,b:81}; let mut r9=P115{a:90,b:91}; let mut r10=P115{a:100,b:101}; let mut r11=P115{a:110,b:111}; let mut r12=P115{a:120,b:121}; let mut r13=P115{a:130,b:131}; let mut r14=P115{a:140,b:141}; let mut r15=P115{a:150,b:151}; let mut r16=P115{a:160,b:161}; let mut r17=P115{a:170,b:171}; let mut r18=P115{a:180,b:181}; let mut r19=P115{a:190,b:191}; let mut r20=P115{a:200,b:201}; let mut r21=P115{a:210,b:211}; let mut r22=P115{a:220,b:221}; let mut r23=P115{a:230,b:231}; let mut r24=P115{a:240,b:241}; let mut r25=P115{a:250,b:251}; let mut r26=P115{a:260,b:261}; let mut r27=P115{a:270,b:271}; let mut r28=P115{a:280,b:281}; let mut r29=P115{a:290,b:291}; let mut r30=P115{a:300,b:301}; let mut sa=SA115{arr:[W2115{inner:Wn115{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2115{inner:Wn115{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2115{inner:Wn115{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12}}; let mut sb=SA115{arr:[W2115{inner:Wn115{r:&mut r15,s:&mut r16},r:&mut r17,s:&mut r18},W2115{inner:Wn115{r:&mut r19,s:&mut r20},r:&mut r21,s:&mut r22}],w:W2115{inner:Wn115{r:&mut r23,s:&mut r24},r:&mut r25,s:&mut r26}}; sa.arr[0]=sb.w; let z=sa.arr[0].inner.r.bump(1); let y=sb.w.inner.r.bump(1);}
