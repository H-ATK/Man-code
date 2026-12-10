/* 鍩哄噯锛氭暟缁勮繛缁啓 + 鏍￠獙鍜岋紙涓?memops.man 鍚岀畻娉曪級 */
#include <stdint.h>

static int64_t buf[4096];

int main(void) {
    int64_t total = 0;
    for (int64_t round = 0; round < 100000; round++) {
        for (int64_t i = 0; i < 4096; i++) buf[i] = i + round;
        for (int64_t j = 0; j < 4096; j++) total += buf[j];
    }
    return (int)(total & 0xff);
}
