struct SV<'a> { v: Vec<&'a mut i64> }
struct SV2<'a> { v: Vec<&'a mut i64> }
struct Inner<'a> { v: Vec<&'a mut i64> }
struct Outer<'a> { i: Inner<'a> }
fn main() {
    let mut b3: i64 = 2; let flag: bool = true;
    let mut sb: SV = SV { v: Vec::new() }; sb.v.push(&mut b3);
    let mut o: Outer = Outer { i: Inner { v: Vec::new() } };
    if flag { o.i = Inner { v: sb.v }; }
    let q: &mut i64 = &mut *o.i.v[0];
    b3 = 5; *q = 6;
}
