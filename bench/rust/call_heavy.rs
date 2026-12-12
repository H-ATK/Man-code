/* 基准：小函数调用密集（与 call_heavy.c 同算法）
   掺 i % 13 避免被 -O2 折成闭式求和 */

#[inline]
fn add3(a: i64, b: i64, c: i64) -> i64 {
    a + b + c
}

fn main() {
    let mut acc: i64 = 0;
    for i in 0..120000000i64 {
        let t = i % 13;
        acc = add3(acc, t, 1);
    }
    std::process::exit((acc as i64 & 0xff) as i32);
}
