/* 基准：移位密集（与 shifts.man 同算法） */
#include <stdint.h>

int main(void) {
    int64_t x = 1, acc = 0;
    for (int64_t i = 0; i < 130000000; i++) {
        x = (x << 1) ^ (i & 0xFFFF);
        x = x & 0xFFFFFFFF;
        acc += (x >> 3);
    }
    return (int)(acc & 0xff);
}
