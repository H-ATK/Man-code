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
struct P16{a:i64,b:i64}
impl P16{ fn bump(&mut self,k:i64)->i64{ self.a+=k; self.a } }
struct S16{a:P16,b:i64}
fn g16(s:&mut S16)->i64{ s.a.bump(s.a.b+1) }
fn main(){ let mut s=S16{a:P16{a:1,b:2},b:3}; g16(&mut s); }
