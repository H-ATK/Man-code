/* 基准：数据相关分支链（与 branches.c 同算法） */

fn main() {
    let mut acc: i64 = 0;
    for i in 0..110000000i64 {
        let m = i % 16;
        if m < 4 {
            acc += i;
        } else if m < 8 {
            acc += 3;
        } else if m < 12 {
            acc -= 5;
        } else {
            acc += i % 3;
        }
    }
    std::process::exit((acc as i64 & 0xff) as i32);
}
