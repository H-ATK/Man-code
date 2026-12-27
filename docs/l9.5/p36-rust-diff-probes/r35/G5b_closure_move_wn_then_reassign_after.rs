struct Pair { a: i64, b: i64 }
struct Wn<'a> { r: &'a mut Pair, s: &'a mut Pair }
struct W2<'a> { inner: Wn<'a>, r: &'a mut Pair, s: &'a mut Pair }
struct SA<'a> { arr: [W2<'a>; 2], w: W2<'a> }
fn take_wn(x: Wn) -> i64 { x.r.a }
fn take_w2(x: W2) -> i64 { x.inner.r.a }
fn main() {
    let mut p1 = Pair { a: 1, b: 2 }; let mut q1 = Pair { a: 3, b: 4 };
    let mut p2 = Pair { a: 5, b: 6 }; let mut q2 = Pair { a: 7, b: 8 };
    let mut p3 = Pair { a: 11, b: 12 }; let mut q3 = Pair { a: 13, b: 14 };
    let mut p4 = Pair { a: 15, b: 16 }; let mut q4 = Pair { a: 17, b: 18 };
    let mut p5 = Pair { a: 21, b: 22 }; let mut q5 = Pair { a: 23, b: 24 };
    let mut p6 = Pair { a: 25, b: 26 }; let mut q6 = Pair { a: 27, b: 28 };
    let mut sa = SA { arr: [W2 { inner: Wn { r: &mut p1, s: &mut q1 }, r: &mut p2, s: &mut q2 }, W2 { inner: Wn { r: &mut p3, s: &mut q3 }, r: &mut p4, s: &mut q4 }], w: W2 { inner: Wn { r: &mut p5, s: &mut q5 }, r: &mut p6, s: &mut q6 } };
    let f = || take_wn(sa.w.inner);
    let z = f();
    sa.w = W2 { inner: Wn { r: &mut p5, s: &mut q5 }, r: &mut p6, s: &mut q6 };
    println!("{z}");

}
