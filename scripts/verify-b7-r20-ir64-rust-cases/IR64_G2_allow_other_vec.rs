struct SV<'a> { v: Vec<&'a mut i64> }
fn f<'a>(sv: &mut SV<'a>, w: &mut Vec<&'a mut i64>, y: &'a mut i64) { let q = &mut *sv.v[0]; w.push(y); *q = 7; }
fn main() { let mut z1 = 1; let mut z2 = 2; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); let mut w: Vec<&mut i64> = Vec::new(); f(&mut sv, &mut w, &mut z2); }
