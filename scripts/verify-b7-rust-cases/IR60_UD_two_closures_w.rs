struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SR<'a> { v: Vec<&'a i64> }
struct WR<'a> { r: &'a mut i64 }
struct Inner<'a> { v: Vec<&'a mut i64>, x: i64 }
struct Outer<'a> { i: Inner<'a> }
fn g(_r: &mut i64) -> i64 { 0 }
fn main() { let mut z1=3; let mut w = WR{r:&mut z1}; let mut f = || -> i64 { *w.r = 7; 0 }; let mut g2 = || -> i64 { *w.r = 8; 0 }; let a = f(); let b = g2(); let _ = (a,b); }
