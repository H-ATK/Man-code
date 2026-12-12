/* 基准：条件累加（与 cond_sum.c 同算法） */

fn main() {
    const N: i64 = 32768;
    let mut v = vec![0i64; 32768];
    for i in 0..N {
        v[i as usize] = (i * 2654435761i64) & 0xFFFF;
    }

    let mut acc: i64 = 0;
    for _pass in 0..3000 {
        for j in 0..N {
            let x = v[j as usize];
            if x > 32768 {
                acc += x;
            }
        }
    }
    std::process::exit((acc as i64 & 0xff) as i32);
}
