/* 基准：小函数调用密集（与 call_heavy.man 同算法）
   掺 i % 13 避免被 -O2 折成闭式求和 */
#include <stdint.h>

static inline int64_t add3(int64_t a, int64_t b, int64_t c) { return a + b + c; }

int main(void) {
    int64_t acc = 0;
    for (int64_t i = 0; i < 120000000; i++) {
        int64_t t = i % 13;
        acc = add3(acc, t, 1);
    }
    return (int)(acc & 0xff);
}
