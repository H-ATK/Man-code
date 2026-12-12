/* 基准：筛法数素数（与 sieve.c 同算法） */

fn main() {
    const N: i64 = 20000000;
    let mut flags = vec![0u8; 20000000];
    let mut i: i64 = 2;
    while i * i < N {
        if flags[i as usize] == 0 {
            let mut j = i * i;
            while j < N {
                flags[j as usize] = 1;
                j += i;
            }
        }
        i += 1;
    }
    let mut count: i64 = 0;
    for k in 2..N {
        if flags[k as usize] == 0 {
            count += 1;
        }
    }
    std::process::exit((count as i64 & 0xff) as i32);
}
