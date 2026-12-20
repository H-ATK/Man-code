/* 真实负载 6/6：分配/释放 churn（与 alloc_churn.man 同数据、同增长策略、同校验和）
 * C 基线按 Man Vec/String 的倍增增长方式 realloc（Vec 从 cap 4 起、String 从 cap 2 起）；
 * 每轮结束 free。编译：clang -O2 -o alloc_churn alloc_churn.c
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    const int64_t viters = 120000;
    const int64_t siters = 60000;
    int64_t acc = 37;
    for (int64_t i = 0; i < viters; i++) {
        int64_t *v = NULL;
        int64_t len = 0, cap = 0;
        for (int64_t k = 0; k < 8; k++) {
            if (len == cap) {
                cap = cap ? cap * 2 : 4;
                v = (int64_t *)realloc(v, sizeof(int64_t) * (size_t)cap);
                if (!v) return 1;
            }
            v[len++] = k;
        }
        int64_t s = 0;
        for (int64_t k = 0; k < 8; k++) s += v[k];
        acc = (acc * 31 + (s & 65535)) & 1073741823LL;
        free(v);
    }
    for (int64_t i = 0; i < siters; i++) {
        int64_t len = 1, cap = 2;
        char *t = (char *)malloc((size_t)cap);
        if (!t) return 1;
        t[0] = 'x';
        t[1] = '\0';
        for (int64_t k = 0; k < 8; k++) {
            if (len + 2 + 1 > cap) {
                cap = cap ? cap * 2 : 4;
                t = (char *)realloc(t, (size_t)cap);
                if (!t) return 1;
            }
            t[len++] = 'a';
            t[len++] = 'b';
            t[len] = '\0';
        }
        acc = (acc * 31 + (len & 65535)) & 1073741823LL;
        free(t);
    }
    printf("CHECKSUM=%lld\n", (long long)acc);
    return 0;
}
