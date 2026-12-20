/* 真实负载 5/6：矩阵乘（与 matmul.man 同数据、同算法、同校验和）
 * 编译：clang -O2 -o matmul matmul.c
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    const int64_t n = 224;
    const int64_t size = n * n;
    int64_t *a = (int64_t *)malloc(sizeof(int64_t) * (size_t)size);
    int64_t *b = (int64_t *)malloc(sizeof(int64_t) * (size_t)size);
    int64_t *c = (int64_t *)malloc(sizeof(int64_t) * (size_t)size);
    if (!a || !b || !c) return 1;
    for (int64_t i = 0; i < n; i++) {
        for (int64_t j = 0; j < n; j++) {
            a[i * n + j] = (i * 7 + j * 3) % 10;
            b[i * n + j] = (i * 5 + j * 11 + 1) % 10;
        }
    }
    for (int64_t i = 0; i < n; i++) {
        for (int64_t j = 0; j < n; j++) {
            int64_t sum = 0;
            for (int64_t k = 0; k < n; k++) {
                sum += a[i * n + k] * b[k * n + j];
            }
            c[i * n + j] = sum;
        }
    }
    int64_t acc = 29;
    for (int64_t idx = 0; idx < size; idx++) {
        acc = (acc * 31 + (c[idx] & 65535)) & 1073741823LL;
    }
    printf("CHECKSUM=%lld\n", (long long)acc);
    free(a);
    free(b);
    free(c);
    return 0;
}
