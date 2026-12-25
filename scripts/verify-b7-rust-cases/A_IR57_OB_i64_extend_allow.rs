struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SR<'a> { v: Vec<&'a i64> }
struct WR<'a> { r: &'a mut i64 }
struct Inner<'a> { v: Vec<&'a mut i64>, x: i64 }
struct Outer<'a> { i: Inner<'a> }
fn g(_r: &mut i64) -> i64 { 0 }
fn main() { let a: [i64; 2] = [1, 2]; let mut v: Vec<i64> = Vec::new(); v.extend(&a); }
