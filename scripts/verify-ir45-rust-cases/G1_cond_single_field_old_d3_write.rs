struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SP2<'a> { a: &'a mut i64, b: &'a mut i64 }
fn main() {
    let mut d3: i64 = 4; let mut b3: i64 = 2; let flag: bool = true;
    let mut sa: SV = SV { v: Vec::new() }; sa.v.push(&mut d3);
    let mut sb: SV = SV { v: Vec::new() }; sb.v.push(&mut b3);
    if flag { sa.v = sb.v; }
    let q: &mut i64 = &mut *sa.v[0];
    d3 = 5; *q = 6;
}
