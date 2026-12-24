struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SP2<'a> { a: &'a mut i64, b: &'a mut i64 }
fn main() {
    let mut a3: i64 = 1; let mut b3: i64 = 2; let flag: bool = true;
    let mut sa: SV = SV { v: Vec::new() }; let mut sb: SV = SV { v: Vec::new() };
    sb.v.push(&mut b3);
    if flag { sa.v.push(&mut a3); }
    sa.v = sb.v;
    let q: &mut i64 = &mut *sa.v[0];
    b3 = 5; *q = 6;
}
