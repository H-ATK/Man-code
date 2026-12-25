struct WR<'a> { r: &'a mut i64 }
enum EW<'a> { A(WR<'a>), B(WR<'a>) }
enum EVV<'a> { A(Vec<&'a mut i64>), B(Vec<&'a mut i64>) }
enum EVB<'a> { A(&'a mut i64), B(&'a mut i64) }
struct O<'a> { w: WR<'a> }
fn main() { let mut z1: i64 = 3; let mut z2: i64 = 4; let e: EVB = EVB::B(&mut z2); let r: &mut i64 = match e { EVB::A(r) => r, EVB::B(r) => r }; z1 = 5; *r = 7; }
