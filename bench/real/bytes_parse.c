/* 真实负载 3/6：字节流解析（与 bytes_parse.man 同数据、同解析、同校验和）
 * 编译：clang -O2 -o bytes_parse bytes_parse.c
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    const int64_t count = 800000;
    unsigned char *buf = (unsigned char *)malloc(8u * 1024u * 1024u);
    if (!buf) return 1;
    int64_t n = 0;
    int64_t x = 777;
    for (int64_t i = 0; i < count; i++) {
        x = (x * 1103515245LL + 12345LL) & 2147483647LL;
        int64_t num = x % 1000;
        if (num >= 100) buf[n++] = (unsigned char)(num / 100 + 48);
        if (num >= 10) buf[n++] = (unsigned char)((num / 10) % 10 + 48);
        buf[n++] = (unsigned char)(num % 10 + 48);
        buf[n++] = (i % 16 == 15) ? 10u : 44u;
    }
    int64_t sum = 0, got = 0, cur = 0;
    for (int64_t j = 0; j < n; j++) {
        unsigned char b = buf[j];
        if (b == 44u || b == 10u) {
            sum = (sum + cur) & 1073741823LL;
            got++;
            cur = 0;
        } else {
            cur = cur * 10 + ((int64_t)b - 48);
        }
    }
    int64_t acc = 11;
    acc = (acc * 31 + (sum & 65535)) & 1073741823LL;
    acc = (acc * 31 + (got & 65535)) & 1073741823LL;
    acc = (acc * 31 + n) & 1073741823LL;
    printf("CHECKSUM=%lld\n", (long long)acc);
    free(buf);
    return 0;
}
