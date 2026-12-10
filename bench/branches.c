/* 基准：数据相关分支链（与 branches.man 同算法） */
#include <stdint.h>

int main(void) {
    int64_t acc = 0;
    for (int64_t i = 0; i < 110000000; i++) {
        int64_t m = i % 16;
        if (m < 4) acc += i;
        else if (m < 8) acc += 3;
        else if (m < 12) acc -= 5;
        else acc += (i % 3);
    }
    return (int)(acc & 0xff);
}
