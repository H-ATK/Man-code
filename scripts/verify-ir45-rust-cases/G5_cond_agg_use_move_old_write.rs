struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SP2<'a> { a: &'a mut i64, b: &'a mut i64 }
fn main() {
    let mut x: i64 = 1; let mut y: i64 = 2; let mut t = SP2 { a: &mut x, b: &mut y };
    let mut z: i64 = 3; let mut w: i64 = 4; let flag: bool = true;
    let mut s = SP2 { a: &mut z, b: &mut w };
    if flag { s = t; }
    let q: &mut i64 = &mut *s.a;
    z = 5; *q = 6;
}
