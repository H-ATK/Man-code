/* 基准：依赖乘法链（与 mul_chain.man 同算法） */
#include <stdint.h>

int main(void) {
    int64_t x = 3;
    for (int64_t i = 0; i < 300000000; i++) {
        x = (x * 1103515245LL + 12345) & 0x7FFFFFFF;
    }
    return (int)(x & 0xff);
}
