/* 基准：位运算（与 bitops.c 同算法） */

fn main() {
    let mut x: i64 = 12345;
    let mut y: i64 = 6789;
    for _i in 0..80000000i64 {
        x = x ^ (y << 3);
        y = y + (x >> 1);
        x = x & 0xFFFFFFF;
        y = y & 0xFFFFFFF;
    }
    let v = x ^ y;
    std::process::exit((v as i64 & 0xff) as i32);
}
