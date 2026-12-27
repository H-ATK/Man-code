#![allow(unused)]
struct P125 { a: i64, b: i64 }
impl P125 { fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a } }
struct Wn125<'a> { r: &'a mut P125, s: &'a mut P125 }
struct W2125<'a> { inner: Wn125<'a>, r: &'a mut P125, s: &'a mut P125 }
struct O2125<'a> { w: W2125<'a> }
struct SA125<'a> { arr: [W2125<'a>; 2], w: W2125<'a> }
fn take_w2(x: W2125) -> i64 { x.inner.r.a }
fn take_wn(x: Wn125) -> i64 { x.r.a }
fn take_o2(x: O2125) -> i64 { x.w.inner.r.a }
fn main(){let mut r1=P125{a:10,b:11}; let mut r2=P125{a:20,b:21}; let mut r3=P125{a:30,b:31}; let mut r4=P125{a:40,b:41}; let mut r5=P125{a:50,b:51}; let mut r6=P125{a:60,b:61}; let mut r7=P125{a:70,b:71}; let mut r8=P125{a:80,b:81}; let mut r9=P125{a:90,b:91}; let mut r10=P125{a:100,b:101}; let mut r11=P125{a:110,b:111}; let mut r12=P125{a:120,b:121}; let mut r13=P125{a:130,b:131}; let mut r14=P125{a:140,b:141}; let mut r15=P125{a:150,b:151}; let mut r16=P125{a:160,b:161}; let mut r17=P125{a:170,b:171}; let mut r18=P125{a:180,b:181}; let mut r19=P125{a:190,b:191}; let mut r20=P125{a:200,b:201}; let mut r21=P125{a:210,b:211}; let mut r22=P125{a:220,b:221}; let mut r23=P125{a:230,b:231}; let mut r24=P125{a:240,b:241}; let mut r25=P125{a:250,b:251}; let mut r26=P125{a:260,b:261}; let mut r27=P125{a:270,b:271}; let mut r28=P125{a:280,b:281}; let mut r29=P125{a:290,b:291}; let mut r30=P125{a:300,b:301}; let mut r31=P125{a:310,b:311}; let mut r32=P125{a:320,b:321}; let mut r33=P125{a:330,b:331}; let mut r34=P125{a:340,b:341}; let mut r35=P125{a:350,b:351}; let mut r36=P125{a:360,b:361}; let mut r37=P125{a:370,b:371}; let mut r38=P125{a:380,b:381}; let mut r39=P125{a:390,b:391}; let mut r40=P125{a:400,b:401}; let mut sa=SA125{arr:[W2125{inner:Wn125{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2125{inner:Wn125{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2125{inner:Wn125{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12}}; let mut vv:Vec<SA125>=Vec::new(); let s1=SA125{arr:[W2125{inner:Wn125{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20},W2125{inner:Wn125{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}],w:W2125{inner:Wn125{r:&mut r25,s:&mut r26},r:&mut r27,s:&mut r28}}; vv.push(s1); let z:i64=vv[0].arr[0].inner.r.a;}
