/* 基准：矩阵×向量（与 matvec.c 同算法） */

const N: usize = 192;

fn main() {
    let mut mat = vec![0i64; N * N];
    let mut vec = [0i64; N];
    let mut out = [0i64; N];

    for i in 0..N * N {
        mat[i] = (i % 7 + 1) as i64;
    }
    for j in 0..N {
        vec[j] = (j + 1) as i64;
    }

    for _pass in 0..3600 {
        for r in 0..N {
            let mut acc: i64 = 0;
            for c in 0..N {
                acc += mat[r * N + c] * vec[c];
            }
            out[r] = acc;
        }
    }

    let mut total: i64 = 0;
    for k in 0..N {
        total += out[k];
    }
    std::process::exit((total as i64 & 0xff) as i32);
}
