/* 基准：整块字节拷贝 + 校验（与 bytecopy.man 同算法） */
#include <stdint.h>

static uint8_t src[65536];
static uint8_t dst[65536];

int main(void) {
    const int64_t n = 65536;
    for (int64_t i = 0; i < n; i++) src[i] = (uint8_t)(i % 251);

    for (int64_t pass = 0; pass < 30000; pass++) {
        for (int64_t k = 0; k < n; k++) dst[k] = src[k];
    }

    int64_t acc = 0;
    for (int64_t j = 0; j < n; j++) acc += (int64_t)dst[j];
    return (int)(acc & 0xff);
}
