/* 基准：移位密集（与 shifts.c 同算法） */

fn main() {
    let mut x: i64 = 1;
    let mut acc: i64 = 0;
    for i in 0..130000000i64 {
        x = (x << 1) ^ (i & 0xFFFF);
        x = x & 0xFFFFFFFF;
        acc += x >> 3;
    }
    std::process::exit((acc as i64 & 0xff) as i32);
}
