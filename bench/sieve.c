/* 基准：筛法数素数（与 sieve.man 同算法） */
#include <stdint.h>

static uint8_t flags[20000000];

int main(void) {
    const int64_t n = 20000000;
    for (int64_t i = 2; i * i < n; i++) {
        if (!flags[i]) {
            for (int64_t j = i * i; j < n; j += i) flags[j] = 1;
        }
    }
    int64_t count = 0;
    for (int64_t k = 2; k < n; k++) if (!flags[k]) count++;
    return (int)(count & 0xff);
}
