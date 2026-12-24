struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SP2<'a> { a: &'a mut i64, b: &'a mut i64 }
fn main() {
    let mut z1: i64 = 9; let mut z2: i64 = 8; let mut y1: i64 = 3; let mut y2: i64 = 4; let mut x1: i64 = 1; let mut x2: i64 = 2;
    let flag: bool = true;
    let mut sc = SA { a: [&mut z1, &mut z2] }; let mut sd = SA { a: [&mut y1, &mut y2] }; let mut se = SA { a: [&mut x1, &mut x2] };
    if flag { sc.a = sd.a; } else { sc.a = se.a; }
    let q: &mut i64 = &mut *sc.a[0];
    y1 = 5; *q = 6;
}
