/* 基准：迭代版斐波那契（与 iter_fib.man 同算法） */
#include <stdint.h>

static int64_t buf[3];

int main(void) {
    int64_t acc = 0;
    for (int64_t pass = 0; pass < 300000; pass++) {
        buf[0] = 0;
        buf[1] = 1;
        for (int64_t i = 2; i < 90; i++) {
            buf[i % 3] = buf[i - 2] + buf[i - 1];
        }
        acc += buf[89 % 3];
    }
    return (int)(acc & 0xff);
}
