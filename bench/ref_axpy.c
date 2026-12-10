/* 基准：双数组 axpy（与 ref_axpy.man 同算法）
 *
 * **故意不用 `restrict`**：C 里两个指针可能重叠，编译器必须保守处理。
 * Man 的借用检查已经排除了别名，所以能发 `noalias` —— 这是语言层的优势，
 * 不是"我们偷偷给了编译器更多信息"。
 *
 * 清零放在函数内（与 Man 侧一致），避免依赖各自的局部数组初始化差异。
 */
#include <stdint.h>

static void run(int64_t *d, int64_t *s, int64_t rounds) {
    for (int64_t i = 0; i < 1024; i++) {
        s[i] = (i % 17) + 1;
        d[i] = 0;
    }
    for (int64_t r = 0; r < rounds; r++) {
        for (int64_t k = 0; k < 1024; k++) {
            d[k] = d[k] + s[k];
        }
    }
}

int main(void) {
    int64_t dst[1024];
    int64_t src[1024];

    run(dst, src, 16000);

    int64_t acc = 0;
    for (int64_t j = 0; j < 1024; j++) acc += dst[j];
    return (int)(acc & 0xff);
}
