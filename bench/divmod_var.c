/* 基准：除法/取模密集（除数变量，与 divmod_var.man 同算法） */
#include <stdint.h>

int main(void) {
    int64_t x = 123456789;
    int64_t acc = 0;
    for (int64_t i = 0; i < 20000000; i++) {
        int64_t d = (i & 15) + 1;
        x = (x / d) % 1000003;
        acc += x;
    }
    return (int)(acc & 0xff);
}
