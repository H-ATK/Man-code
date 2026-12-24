struct SV<'a> { v: Vec<&'a mut i64> }
struct SV2<'a> { v: Vec<&'a mut i64> }
struct Inner<'a> { v: Vec<&'a mut i64> }
struct Outer<'a> { i: Inner<'a> }
fn main() {
    let mut b3: i64 = 2; let mut c3: i64 = 3; let flag: bool = true;
    let mut sb: SV = SV { v: Vec::new() }; let mut sc: SV = SV { v: Vec::new() };
    sb.v.push(&mut b3); sc.v.push(&mut c3);
    let mut o: Outer = Outer { i: Inner { v: Vec::new() } };
    if flag { o = Outer { i: Inner { v: sb.v } }; } else { o = Outer { i: Inner { v: sc.v } }; }
    let q: &mut i64 = &mut *o.i.v[0]; *q = 6; b3 = 5; c3 = 7;
}
