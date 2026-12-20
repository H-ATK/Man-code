/* 真实负载 4/6：文本构建（与 text_build.man 同格式、同数据、同校验和）
 * 编译：clang -O2 -o text_build text_build.c
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    const int64_t lines = 400000;
    char *sb = (char *)malloc(32u * 1024u * 1024u);
    if (!sb) return 1;
    int64_t total = 0;
    int64_t acc = 23;
    char line[64];
    for (int64_t i = 0; i < lines; i++) {
        int n = snprintf(line, sizeof(line), "item-%lld=%lld\n", (long long)i, (long long)(i * 7));
        if (n < 0) return 2;
        acc = (acc * 31 + (int64_t)n) & 1073741823LL;
        for (int k = 0; k < n; k++) sb[total + k] = line[k];
        total += n;
    }
    acc = (acc * 31 + total) & 1073741823LL;
    printf("CHECKSUM=%lld\n", (long long)acc);
    free(sb);
    return 0;
}
