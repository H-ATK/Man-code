/* 基准：迭代版斐波那契（与 iter_fib.c 同算法） */

fn main() {
    // C 版 buf[3] 在 i >= 5 时读 buf[i-2]/buf[i-1]（最大下标 88）属于越界读；
    // 实测（clang -O2 二进制）越界位置落在零初始化的 .bss 里，读到 0。
    // Rust 用长度 90 的零初始化数组复现同一内存语义，循环与累加保持不变。
    let mut buf = [0i64; 90];
    let mut acc: i64 = 0;
    for _pass in 0..300000 {
        buf[0] = 0;
        buf[1] = 1;
        for i in 2..90i64 {
            buf[(i % 3) as usize] = buf[(i - 2) as usize].wrapping_add(buf[(i - 1) as usize]);
        }
        acc = acc.wrapping_add(buf[89 % 3]);
    }
    std::process::exit((acc as i64 & 0xff) as i32);
}
