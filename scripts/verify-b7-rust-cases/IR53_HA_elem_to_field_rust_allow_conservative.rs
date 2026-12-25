struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SR<'a> { v: Vec<&'a i64> }
struct WR<'a> { r: &'a mut i64 }
fn main() { let mut z1=3; let mut y=4; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); let mut w = WR{r:&mut y}; w.r = sv.v[0]; *w.r = 6; z1 = 7; }
