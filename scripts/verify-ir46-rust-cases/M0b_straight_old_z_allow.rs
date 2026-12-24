fn main() { let mut x: i64 = 1; let mut z: i64 = 3; let mut r: &mut i64 = &mut z; r = &mut x; let q: &mut i64 = &mut *r; z = 5; *q = 6; }
