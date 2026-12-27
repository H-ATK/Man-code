#![allow(unused)]
struct P128 { a: i64, b: i64 }
struct Wn128<'a> { r: &'a mut P128, s: &'a mut P128 }
struct W2128<'a> { inner: Wn128<'a>, r: &'a mut P128, s: &'a mut P128 }
struct SA128<'a> { arr: [W2128<'a>; 2], w: W2128<'a> }
fn take_w2(x: W2128) -> i64 { x.inner.r.a }
fn main(){let mut r1=P128{a:10,b:11}; let mut r2=P128{a:20,b:21}; let mut r3=P128{a:30,b:31}; let mut r4=P128{a:40,b:41}; let mut r5=P128{a:50,b:51}; let mut r6=P128{a:60,b:61}; let mut r7=P128{a:70,b:71}; let mut r8=P128{a:80,b:81}; let mut r9=P128{a:90,b:91}; let mut r10=P128{a:100,b:101}; let mut r11=P128{a:110,b:111}; let mut r12=P128{a:120,b:121}; let mut r13=P128{a:130,b:131}; let mut p16=P128{a:33,b:34}; let mut q16=P128{a:35,b:36}; let mut sa=SA128{arr:[W2128{inner:Wn128{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2128{inner:Wn128{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2128{inner:Wn128{r:&mut p16,s:&mut q16},r:&mut r11,s:&mut r12}}; let mut vv:Vec<W2128>=Vec::new(); let f=|| -> i64 { take_w2(sa.w) }; let g=|| -> i64 { f() }; let x=g; let y=x; let h=|| -> i64 { y() }; let z1=h(); let z2=h();}
