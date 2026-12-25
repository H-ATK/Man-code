struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SR<'a> { v: Vec<&'a i64> }
struct WR<'a> { r: &'a mut i64 }
struct Inner<'a> { v: Vec<&'a mut i64>, x: i64 }
struct Outer<'a> { i: Inner<'a> }
fn g(_r: &mut i64) -> i64 { 0 }
fn main() { let mut z1=3; let mut y=4; let mut w = WR{r:&mut z1}; let q: &mut i64 = &mut *w.r; let k: i64 = 0; let r: &mut i64 = match k { 0 => w.r, _ => &mut y }; *q = 7; *r = 6; }
