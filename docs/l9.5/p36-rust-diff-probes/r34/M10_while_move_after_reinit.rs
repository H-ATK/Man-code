struct Pair { a: i64, b: i64 }
struct Wn<'a> { r: &'a mut Pair, s: &'a mut Pair }
struct W2<'a> { inner: Wn<'a>, r: &'a mut Pair, s: &'a mut Pair }
struct SA<'a> { arr: [W2<'a>; 2], w: W2<'a> }
struct SB<'a> { arr: [W2<'a>; 2], w: W2<'a> }
fn rd_sa(x: &SA) -> i64 { x.arr[0].inner.r.a }
fn rd_w(x: &W2) -> i64 { x.inner.r.a }
fn main() {
    let mut p1 = Pair { a: 1, b: 2 }; let mut q1 = Pair { a: 3, b: 4 };
    let mut p2 = Pair { a: 5, b: 6 }; let mut q2 = Pair { a: 7, b: 8 };
    let mut p3 = Pair { a: 11, b: 12 }; let mut q3 = Pair { a: 13, b: 14 };
    let mut p4 = Pair { a: 15, b: 16 }; let mut q4 = Pair { a: 17, b: 18 };
    let mut p5 = Pair { a: 21, b: 22 }; let mut q5 = Pair { a: 23, b: 24 };
    let mut p6 = Pair { a: 25, b: 26 }; let mut q6 = Pair { a: 27, b: 28 };
    let mut p7 = Pair { a: 31, b: 32 }; let mut q7 = Pair { a: 33, b: 34 };
    let mut p8 = Pair { a: 35, b: 36 }; let mut q8 = Pair { a: 37, b: 38 };
    let mut p9 = Pair { a: 41, b: 42 }; let mut q9 = Pair { a: 43, b: 44 };
    let mut p10 = Pair { a: 45, b: 46 }; let mut q10 = Pair { a: 47, b: 48 };
    let mut p11 = Pair { a: 51, b: 52 }; let mut q11 = Pair { a: 53, b: 54 };
    let mut p12 = Pair { a: 55, b: 56 }; let mut q12 = Pair { a: 57, b: 58 };
    let mut p13 = Pair { a: 61, b: 62 }; let mut q13 = Pair { a: 63, b: 64 };
    let mut p14 = Pair { a: 65, b: 66 }; let mut q14 = Pair { a: 67, b: 68 };
    let mut p15 = Pair { a: 71, b: 72 }; let mut q15 = Pair { a: 73, b: 74 };
    let mut p16 = Pair { a: 75, b: 76 }; let mut q16 = Pair { a: 77, b: 78 };
    let mut sa = SA { arr: [W2 { inner: Wn { r: &mut p1, s: &mut q1 }, r: &mut p2, s: &mut q2 }, W2 { inner: Wn { r: &mut p3, s: &mut q3 }, r: &mut p4, s: &mut q4 }], w: W2 { inner: Wn { r: &mut p5, s: &mut q5 }, r: &mut p6, s: &mut q6 } };
    let mut sb = SB { arr: [W2 { inner: Wn { r: &mut p7, s: &mut q7 }, r: &mut p8, s: &mut q8 }, W2 { inner: Wn { r: &mut p9, s: &mut q9 }, r: &mut p10, s: &mut q10 }], w: W2 { inner: Wn { r: &mut p11, s: &mut q11 }, r: &mut p12, s: &mut q12 } };
    let mut i = 0;
    while i < 2 {
        sa.w = W2 { inner: Wn { r: &mut p13, s: &mut q13 }, r: &mut p14, s: &mut q14 };
        let _g = sa.w;
        sa.w = W2 { inner: Wn { r: &mut p13, s: &mut q13 }, r: &mut p14, s: &mut q14 };
        i += 1;
    }
    let z = sa.w.inner.r.a;
    println!("{z}");
}
