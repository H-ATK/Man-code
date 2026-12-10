/* 基准：多层嵌套分支（与 nested_if.man 同算法） */
#include <stdint.h>

int main(void) {
    int64_t acc = 0;
    for (int64_t i = 0; i < 210000000; i++) {
        int64_t a = i & 3;
        if (a == 0) {
            int64_t b = i & 7;
            if (b < 3) acc += 1;
            else if (b < 6) acc += 2;
            else acc -= 1;
        } else if (a == 2) {
            int64_t c = i & 15;
            if (c > 8) acc += 4;
            else acc -= 2;
        } else {
            acc += 3;
        }
    }
    return (int)(acc & 0xff);
}
