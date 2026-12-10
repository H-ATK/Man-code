/* 基准：位计数（与 popcount.man 同算法） */
#include <stdint.h>

int main(void) {
    int64_t acc = 0;
    for (int64_t i = 0; i < 20000000; i++) {
        int64_t v = (i * 2654435761LL) & 0xFFFF;
        while (v != 0) {
            acc += (v & 1);
            v >>= 1;
        }
    }
    return (int)(acc & 0xff);
}
