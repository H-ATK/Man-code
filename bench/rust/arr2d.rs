/* 基准：二维数组遍历（与 arr2d.c 同算法） */

fn main() {
    const N: i64 = 256;
    let mut m = vec![0i64; 65536];
    for i in 0..65536i64 {
        m[i as usize] = i % 131;
    }

    let mut acc: i64 = 0;
    for _pass in 0..3000i64 {
        for r in 0..N {
            for c in 0..N {
                acc += m[(r * N + c) as usize];
            }
        }
    }
    std::process::exit((acc as i64 & 0xff) as i32);
}
