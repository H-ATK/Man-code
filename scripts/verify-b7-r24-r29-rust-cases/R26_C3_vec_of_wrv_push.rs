struct WR<'a> { r: &'a mut i64 }
struct WRV<'a> { v: Vec<&'a mut i64> }
struct O<'a> { w: WR<'a> }
struct O2<'a> { w: WRV<'a> }
enum EW<'a> { A(WR<'a>), B(WR<'a>) }
enum EW3<'a> { A(WRV<'a>), B(WRV<'a>) }
fn two(a: &mut i64, b: &mut i64) -> i64 { *a = 1; *b = 2; 0 }
fn take(a: &mut i64, b: i64) -> i64 { *a = 1; b }
fn sh(a: &i64, b: &i64) -> i64 { *a + *b }
fn read2(a: &i64, b: i64, c: &i64) -> i64 { *a + b + *c }
fn fsh(a: &i64, b: i64) -> i64 { *a + b }
fn fshm(a: &mut i64, b: i64) -> i64 { *a = 1; b }
fn apply_sh(f: fn(&i64, &i64) -> i64, r: &mut i64) -> i64 { f(r, r) }
fn main() { let mut z1=3; let mut v:Vec<&mut i64>=Vec::new(); v.push(&mut z1); let mut p:Vec<WRV>=Vec::new(); p.push(WRV{v}); z1=5; let v2:Vec<&mut i64>=Vec::new(); p.push(WRV{v:v2}); }
