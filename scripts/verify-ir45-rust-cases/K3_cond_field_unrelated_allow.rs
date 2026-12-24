struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SP2<'a> { a: &'a mut i64, b: &'a mut i64 }
fn main() {
    let mut b3: i64 = 2; let mut c3: i64 = 3; let mut d3: i64 = 4; let flag: bool = true;
    let mut sa: SV = SV { v: Vec::new() }; let mut sb: SV = SV { v: Vec::new() }; let mut sc: SV = SV { v: Vec::new() };
    sb.v.push(&mut b3); sc.v.push(&mut c3);
    if flag { sa.v = sb.v; } else { sa.v = sc.v; }
    let q: &mut i64 = &mut *sa.v[0]; d3 = 5; *q = 6;
}
