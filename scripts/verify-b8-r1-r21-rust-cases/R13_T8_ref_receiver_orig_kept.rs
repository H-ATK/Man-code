#![allow(unused)]
struct WR<'a> { r: &'a mut i64 }
struct WR2<'a> { r: &'a mut i64, s: &'a mut i64 }
struct O<'a> { w: WR<'a> }
fn two(a: &mut i64, b: &mut i64) -> i64 { *a = 1; *b = 2; 0 }
fn take(a: &mut i64, b: i64) -> i64 { *a = 1; b }
fn sh(a: &i64, b: &i64) -> i64 { *a + *b }
fn sh2(a: &i64, b: i64) -> i64 { *a + b }
fn tm(a: &mut i64, b: &mut i64) -> i64 { *a = 1; *b = 2; 0 }
fn add2(a: i64, b: i64) -> i64 { a + b }
fn add3(a: i64, b: i64, c: i64) -> i64 { a + b + c }
fn take2(a: &mut i64, b: i64) -> i64 { *a = 1; b }
fn take3(a: i64, b: &mut i64) -> i64 { *b = 1; a }
fn f2(a: i64, b: &mut i64) -> i64 { *b = a; a }
fn f3(a: &mut i64, b: i64) -> i64 { *a = b; b }
fn apply_sh(f: fn(&i64, &i64) -> i64, r: &mut i64) -> i64 { f(r, r) }
struct P13{a:i64,b:i64}
impl P13{ fn bump(&mut self,k:i64)->i64{ self.a+=k; self.a } fn bump2(&mut self,x:i64,y:i64)->i64{ self.a+=x+y; self.a } }
fn h13(x:&mut P13)->i64{ x.a+=1; 0 }
fn main(){ let mut p=P13{a:1,b:2}; let r=&mut p; let v=r.bump(p.b+1); }
