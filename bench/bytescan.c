/* 基准：字节流扫描（与 bytescan.man 同算法） */
#include <stdint.h>

static uint8_t data[65536];

int main(void) {
    const int64_t n = 65536;
    for (int64_t i = 0; i < n; i++) data[i] = (uint8_t)(i % 251);

    int64_t total = 0;
    for (int64_t pass = 0; pass < 6000; pass++) {
        for (int64_t j = 0; j < n; j++) {
            uint8_t b = data[j];
            if (b != 0) total += (int64_t)b;
        }
    }
    return (int)(total & 0xff);
}
