struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SP2<'a> { a: &'a mut i64, b: &'a mut i64 }
fn main() {
    let mut b3: i64 = 2; let mut c3: i64 = 3; let flag: bool = true;
    let mut w: Vec<&mut i64> = Vec::new(); let mut u: Vec<&mut i64> = Vec::new();
    w.push(&mut b3); u.push(&mut c3);
    let mut v: Vec<&mut i64> = Vec::new();
    if flag { v = w; } else { v = u; }
    let q: &mut i64 = &mut *v[0];
    b3 = 5; *q = 6;
}
