/* 基准：矩阵×向量（与 matvec.man 同算法） */
#include <stdint.h>

#define N 192

static int64_t mat[N * N];
static int64_t vec[N];
static int64_t out[N];

int main(void) {
    for (int64_t i = 0; i < N * N; i++) mat[i] = (i % 7) + 1;
    for (int64_t j = 0; j < N; j++) vec[j] = j + 1;

    for (int64_t pass = 0; pass < 3600; pass++) {
        for (int64_t r = 0; r < N; r++) {
            int64_t acc = 0;
            for (int64_t c = 0; c < N; c++) acc += mat[r * N + c] * vec[c];
            out[r] = acc;
        }
    }

    int64_t total = 0;
    for (int64_t k = 0; k < N; k++) total += out[k];
    return (int)(total & 0xff);
}
