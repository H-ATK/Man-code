/* 基准：双数组 axpy（与 ref_axpy.c 同算法）
 *
 * **故意不用 `restrict`**：C 里两个指针可能重叠，编译器必须保守处理。
 *
 * 清零放在函数内（与 C 侧一致），避免依赖各自的局部数组初始化差异。
 */
fn run(d: &mut [i64], s: &mut [i64], rounds: i64) {
    for i in 0..1024 {
        s[i] = (i % 17) as i64 + 1;
        d[i] = 0;
    }
    for _r in 0..rounds {
        for k in 0..1024 {
            d[k] = d[k] + s[k];
        }
    }
}

fn main() {
    let mut dst = [0i64; 1024];
    let mut src = [0i64; 1024];

    run(&mut dst, &mut src, 16000);

    let mut acc: i64 = 0;
    for j in 0..1024 {
        acc += dst[j];
    }
    std::process::exit((acc as i64 & 0xff) as i32);
}
