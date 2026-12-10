/* 基准：位运算（与 bitops.man 同算法） */
#include <stdint.h>

int main(void) {
    int64_t x = 12345, y = 6789;
    for (int64_t i = 0; i < 80000000; i++) {
        x = x ^ (y << 3);
        y = y + (x >> 1);
        x = x & 0xFFFFFFF;
        y = y & 0xFFFFFFF;
    }
    return (int)((x ^ y) & 0xff);
}
