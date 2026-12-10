/* 基准：递归调用开销（与 fib.man 同算法） */
#include <stdint.h>

static int64_t fib(int64_t n) {
    if (n < 2) return n;
    return fib(n - 1) + fib(n - 2);
}

int main(void) {
    return (int)(fib(38) & 0xff);
}
