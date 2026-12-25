struct WR<'a> { r: &'a mut i64 }
enum EW<'a> { A(WR<'a>), B(WR<'a>) }
enum EVV<'a> { A(Vec<&'a mut i64>), B(Vec<&'a mut i64>) }
enum EVB<'a> { A(&'a mut i64), B(&'a mut i64) }
struct O<'a> { w: WR<'a> }
fn main() { let mut z1: i64 = 3; let o = O{w:WR{r:&mut z1}}; let w = o.w; z1 = 5; *w.r = 7; }
