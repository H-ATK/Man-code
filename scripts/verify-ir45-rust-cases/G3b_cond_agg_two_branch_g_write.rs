struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SP2<'a> { a: &'a mut i64, b: &'a mut i64 }
fn main() {
    let mut x: i64 = 1; let mut y: i64 = 2; let mut e: i64 = 3; let mut f: i64 = 4; let mut g: i64 = 5; let mut h: i64 = 6;
    let flag: bool = false;
    let mut s = SP2 { a: &mut e, b: &mut f };
    if flag { s = SP2 { a: &mut x, b: &mut y }; } else { s = SP2 { a: &mut g, b: &mut h }; }
    let q: &mut i64 = &mut *s.a;
    g = 5; *q = 6;
}
