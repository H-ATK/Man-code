/* 基准：分支 + 取模的混合循环（与 loop_mix.man 同算法） */
#include <stdint.h>

int main(void) {
    int64_t s = 0;
    for (int64_t i = 0; i < 110000000; i++) {
        if (i % 3 == 0) s += i;
        else s -= (i % 7);
    }
    return (int)(s & 0xff);
}
