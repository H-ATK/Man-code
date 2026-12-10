/* 基准：指针追逐（与 ptrchase.man 同算法） */
#include <stdint.h>

static int64_t next[65536];

int main(void) {
    for (int64_t i = 0; i < 65536; i++) next[i] = (i * 7919 + 13) % 65536;

    int64_t idx = 0, acc = 0;
    for (int64_t step = 0; step < 20000000; step++) {
        idx = next[idx];
        acc += idx;
    }
    return (int)(acc & 0xff);
}
