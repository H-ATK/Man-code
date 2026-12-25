struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SR<'a> { v: Vec<&'a i64> }
struct WR<'a> { r: &'a mut i64 }
fn main() { let mut z1=3; let q: &mut i64 = &mut z1; let f = || -> i64 { *q }; let a = f(); *q = 6; let _ = a; }
