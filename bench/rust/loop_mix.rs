/* 基准：分支 + 取模的混合循环（与 loop_mix.c 同算法） */

fn main() {
    let mut s: i64 = 0;
    for i in 0..110000000i64 {
        if i % 3 == 0 {
            s += i;
        } else {
            s -= i % 7;
        }
    }
    std::process::exit((s as i64 & 0xff) as i32);
}
