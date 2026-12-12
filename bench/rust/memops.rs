/* 基准：数组连续写 + 校验和（与 memops.c 同算法） */

fn main() {
    let mut buf = vec![0i64; 4096];
    let mut total: i64 = 0;
    for round in 0..100000i64 {
        for i in 0..4096i64 {
            buf[i as usize] = i + round;
        }
        for j in 0..4096i64 {
            total += buf[j as usize];
        }
    }
    std::process::exit((total as i64 & 0xff) as i32);
}
