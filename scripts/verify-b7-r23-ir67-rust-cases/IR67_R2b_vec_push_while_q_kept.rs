struct WR<'a> { r: &'a mut i64 }
enum EW<'a> { A(WR<'a>), B(WR<'a>) }
enum EVV<'a> { A(Vec<&'a mut i64>), B(Vec<&'a mut i64>) }
enum EVB<'a> { A(&'a mut i64), B(&'a mut i64) }
struct O<'a> { w: WR<'a> }
fn main() { let mut z1: i64 = 3; let mut v: Vec<&mut i64> = Vec::new(); v.push(&mut z1); let e: EVV = EVV::A(v); let mut w = match e { EVV::A(w) => w, EVV::B(w) => w }; let q = &mut *w[0]; let mut y: i64 = 5; w.push(&mut y); *q = 7; }
