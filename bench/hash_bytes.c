/* 基准：字节串哈希（FNV-1a，与 hash_bytes.man 同算法） */
#include <stdint.h>

static uint8_t text[4096];

int main(void) {
    const int64_t n = 4096;
    for (int64_t i = 0; i < n; i++) text[i] = (uint8_t)((i * 37) % 26 + 97);

    int64_t acc = 0;
    for (int64_t pass = 0; pass < 20000; pass++) {
        int64_t h = 1469598103934665603LL;
        for (int64_t j = 0; j < n; j++) {
            h ^= (int64_t)text[j];
            h = (h * 1099511628211LL) & 0x7FFFFFFFFFFFFFFFLL;
        }
        acc += (h & 0xFFFF);
    }
    return (int)(acc & 0xff);
}
