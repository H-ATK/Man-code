/* 基准：依赖乘法链（与 mul_chain.c 同算法） */

fn main() {
    let mut x: i64 = 3;
    for _i in 0..300000000i64 {
        x = (x * 1103515245 + 12345) & 0x7FFFFFFF;
    }
    std::process::exit((x as i64 & 0xff) as i32);
}
