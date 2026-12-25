struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SR<'a> { v: Vec<&'a i64> }
struct WR<'a> { r: &'a mut i64 }
struct Inner<'a> { v: Vec<&'a mut i64>, x: i64 }
struct Outer<'a> { i: Inner<'a> }
fn g(_r: &mut i64) -> i64 { 0 }
fn main() { let mut z1=3; let mut z2=4; let mut y=5; let mut w=6; let mut sa = SA{a:[&mut z1, &mut z2]}; let q = &mut *sa.a[0]; sa.a = [&mut y, &mut w]; z1 = 7; *q = 6; }
