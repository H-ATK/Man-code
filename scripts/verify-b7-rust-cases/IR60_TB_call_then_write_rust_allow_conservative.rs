struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SR<'a> { v: Vec<&'a i64> }
struct WR<'a> { r: &'a mut i64 }
fn main() { let mut z1=3; let mut w = WR{r:&mut z1}; let mut f = || -> i64 { *w.r = 7; 0 }; let a = f(); *w.r = 6; let _ = a; }
