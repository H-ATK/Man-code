/* 基准：二维数组遍历（与 arr2d.man 同算法） */
#include <stdint.h>

static int64_t m[65536];

int main(void) {
    const int64_t n = 256;
    for (int64_t i = 0; i < 65536; i++) m[i] = (i % 131);

    int64_t acc = 0;
    for (int64_t pass = 0; pass < 3000; pass++) {
        for (int64_t r = 0; r < n; r++) {
            for (int64_t c = 0; c < n; c++) acc += m[r * n + c];
        }
    }
    return (int)(acc & 0xff);
}
