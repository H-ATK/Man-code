/* 基准：字节串哈希（FNV-1a，与 hash_bytes.c 同算法） */

fn main() {
    const N: usize = 4096;
    let mut text = [0u8; N];
    for i in 0..N {
        text[i] = ((i * 37) % 26 + 97) as u8;
    }

    let mut acc: i64 = 0;
    for _pass in 0..20000 {
        let mut h: i64 = 1469598103934665603;
        for j in 0..N {
            h ^= text[j] as i64;
            h = h.wrapping_mul(1099511628211) & 0x7FFFFFFFFFFFFFFF;
        }
        acc += h & 0xFFFF;
    }
    std::process::exit((acc as i64 & 0xff) as i32);
}
