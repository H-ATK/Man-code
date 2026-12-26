#![allow(unused)]
struct Pair { a: i64, b: i64 }
struct W22<'a> { r: &'a mut Pair, s: &'a mut Pair }
fn f(a: i64, b: i64) -> i64 { a + b }
fn main(){ let mut p=Pair{a:1,b:2}; let mut q=Pair{a:3,b:4}; let mut w=W22{r:&mut p,s:&mut q}; let x=w.r.b + q.b; let y=w.s.b; }
