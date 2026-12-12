/* 基准：指针追逐（与 ptrchase.c 同算法） */

fn main() {
    let mut next = vec![0i64; 65536];
    for i in 0..65536i64 {
        next[i as usize] = (i * 7919 + 13) % 65536;
    }

    let mut idx: i64 = 0;
    let mut acc: i64 = 0;
    for _step in 0..20000000 {
        idx = next[idx as usize];
        acc += idx;
    }
    std::process::exit((acc as i64 & 0xff) as i32);
}
