/* 基准：多层嵌套分支（与 nested_if.c 同算法） */

fn main() {
    let mut acc: i64 = 0;
    for i in 0..210000000i64 {
        let a = i & 3;
        if a == 0 {
            let b = i & 7;
            if b < 3 {
                acc += 1;
            } else if b < 6 {
                acc += 2;
            } else {
                acc -= 1;
            }
        } else if a == 2 {
            let c = i & 15;
            if c > 8 {
                acc += 4;
            } else {
                acc -= 2;
            }
        } else {
            acc += 3;
        }
    }
    std::process::exit((acc as i64 & 0xff) as i32);
}
