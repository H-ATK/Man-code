/* 基准：位计数（与 popcount.c 同算法） */

fn main() {
    let mut acc: i64 = 0;
    for i in 0..20000000i64 {
        let mut v = (i * 2654435761i64) & 0xFFFF;
        while v != 0 {
            acc += v & 1;
            v >>= 1;
        }
    }
    std::process::exit((acc as i64 & 0xff) as i32);
}
