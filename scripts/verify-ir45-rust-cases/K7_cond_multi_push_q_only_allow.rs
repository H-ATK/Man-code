struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SP2<'a> { a: &'a mut i64, b: &'a mut i64 }
fn main() {
    let mut a3: i64 = 1; let mut b3: i64 = 2; let flag: bool = true;
    let mut sv: SV = SV { v: Vec::new() };
    if flag { sv.v.push(&mut a3); } else { sv.v.push(&mut b3); }
    let q: &mut i64 = &mut *sv.v[0]; *q = 6;
    a3 = 9; b3 = 9;
}
