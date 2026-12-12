/* 基准：整块字节拷贝 + 校验（与 bytecopy.c 同算法） */

fn main() {
    const N: usize = 65536;
    let mut src = [0u8; N];
    let mut dst = [0u8; N];
    for i in 0..N {
        src[i] = (i % 251) as u8;
    }

    for _pass in 0..30000 {
        for k in 0..N {
            dst[k] = src[k];
        }
    }

    let mut acc: i64 = 0;
    for j in 0..N {
        acc += dst[j] as i64;
    }
    std::process::exit((acc as i64 & 0xff) as i32);
}
