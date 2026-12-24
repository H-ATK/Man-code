struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct W<'a> { r: &'a mut i64 }
fn main() { let mut x=1; let mut y=2; let mut z=3; let flag: bool = false; let mut w: W = W{r:&mut z}; if flag { w.r = &mut x; } else { w.r = &mut y; } let q: &mut i64 = &mut *w.r; *q = 6; x = 5; y = 5; z = 5; }
