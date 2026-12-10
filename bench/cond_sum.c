/* 基准：条件累加（与 cond_sum.man 同算法） */
#include <stdint.h>

static int64_t v[32768];

int main(void) {
    const int64_t n = 32768;
    for (int64_t i = 0; i < n; i++) v[i] = (i * 2654435761LL) & 0xFFFF;

    int64_t acc = 0;
    for (int64_t pass = 0; pass < 3000; pass++) {
        for (int64_t j = 0; j < n; j++) {
            int64_t x = v[j];
            if (x > 32768) acc += x;
        }
    }
    return (int)(acc & 0xff);
}
