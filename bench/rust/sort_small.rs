/* 基准：小数组插入排序（与 sort_small.c 同算法） */

fn main() {
    let mut a = [0i64; 64];
    let mut acc: i64 = 0;
    for pass in 0..44000i64 {
        for i in 0..64i64 {
            a[i as usize] = (i * 31 + pass * 17) % 97;
        }

        for k in 1..64i64 {
            let key = a[k as usize];
            let mut j = k - 1;
            let mut go = true;
            while go {
                if j < 0 {
                    go = false;
                } else if a[j as usize] > key {
                    a[(j + 1) as usize] = a[j as usize];
                    j -= 1;
                } else {
                    go = false;
                }
            }
            a[(j + 1) as usize] = key;
        }
        acc += a[0];
    }
    std::process::exit((acc as i64 & 0xff) as i32);
}
