/* 基准：字节流扫描（与 bytescan.c 同算法） */

fn main() {
    const N: usize = 65536;
    let mut data = [0u8; N];
    for i in 0..N {
        data[i] = (i % 251) as u8;
    }

    let mut total: i64 = 0;
    for _pass in 0..6000 {
        for j in 0..N {
            let b = data[j];
            if b != 0 {
                total += b as i64;
            }
        }
    }
    std::process::exit((total as i64 & 0xff) as i32);
}
