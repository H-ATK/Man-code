#![allow(unused)]
struct P118 { a: i64, b: i64 }
impl P118 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
}
struct Wn118<'a> { r: &'a mut P118, s: &'a mut P118 }
struct W2118<'a> { inner: Wn118<'a>, r: &'a mut P118, s: &'a mut P118 }
struct O2118<'a> { w: W2118<'a> }
struct SA118<'a> { arr: [W2118<'a>; 2], w: W2118<'a> }
fn take_w2(x: W2118) -> i64 { x.inner.r.a }
fn take_wn(x: Wn118) -> i64 { x.r.a }
fn take_two(x: W2118, y: W2118) -> i64 { x.inner.r.a + y.inner.r.a }
fn vget(v: &mut Vec<i64>) -> i64 { v[0] }
fn vset(v: &mut Vec<i64>, x: i64) { v[0] = x }
fn main(){let mut r1=P118{a:10,b:11}; let mut r2=P118{a:20,b:21}; let mut r3=P118{a:30,b:31}; let mut r4=P118{a:40,b:41}; let mut r5=P118{a:50,b:51}; let mut r6=P118{a:60,b:61}; let mut r7=P118{a:70,b:71}; let mut r8=P118{a:80,b:81}; let mut r9=P118{a:90,b:91}; let mut r10=P118{a:100,b:101}; let mut r11=P118{a:110,b:111}; let mut r12=P118{a:120,b:121}; let mut r13=P118{a:130,b:131}; let mut r14=P118{a:140,b:141}; let mut r15=P118{a:150,b:151}; let mut r16=P118{a:160,b:161}; let mut r17=P118{a:170,b:171}; let mut r18=P118{a:180,b:181}; let mut r19=P118{a:190,b:191}; let mut r20=P118{a:200,b:201}; let mut r21=P118{a:210,b:211}; let mut r22=P118{a:220,b:221}; let mut r23=P118{a:230,b:231}; let mut r24=P118{a:240,b:241}; let mut r25=P118{a:250,b:251}; let mut r26=P118{a:260,b:261}; let mut r27=P118{a:270,b:271}; let mut r28=P118{a:280,b:281}; let mut r29=P118{a:290,b:291}; let mut r30=P118{a:300,b:301}; let mut r31=P118{a:310,b:311}; let mut r32=P118{a:320,b:321}; let mut r33=P118{a:330,b:331}; let mut r34=P118{a:340,b:341}; let mut r35=P118{a:350,b:351}; let mut r36=P118{a:360,b:361}; let mut r37=P118{a:370,b:371}; let mut r38=P118{a:380,b:381}; let mut r39=P118{a:390,b:391}; let mut r40=P118{a:400,b:401}; let c=1i64; let mut sa=SA118{arr:[W2118{inner:Wn118{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2118{inner:Wn118{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2118{inner:Wn118{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12}}; let mut vv:Vec<W2118>=Vec::new(); let w1=W2118{inner:Wn118{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}; vv.push(w1); vv.insert(0,sa.w); let y=sa.w.inner.r.a;}
