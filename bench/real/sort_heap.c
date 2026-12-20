/* 真实负载 1/6：堆排序（与 sort_heap.man 同算法、同数据、同校验和）
 * 编译：clang -O2 -o sort_heap sort_heap.c
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static void sift_down(int64_t *v, int64_t root, int64_t n) {
    int go = 1;
    while (go) {
        int64_t child = root * 2 + 1;
        if (child >= n) {
            go = 0;
        } else {
            int64_t r = child + 1;
            if (r < n && v[r] > v[child]) {
                child = r;
            }
            if (v[root] < v[child]) {
                int64_t tmp = v[root];
                v[root] = v[child];
                v[child] = tmp;
                root = child;
            } else {
                go = 0;
            }
        }
    }
}

int main(void) {
    const int64_t n = 600000;
    int64_t *v = (int64_t *)malloc((size_t)n * sizeof(int64_t));
    if (!v) return 1;
    int64_t x = 12345;
    for (int64_t i = 0; i < n; i++) {
        x = (x * 1103515245LL + 12345LL) & 2147483647LL;
        v[i] = x;
    }
    for (int64_t start = n / 2 - 1; start >= 0; start--) {
        sift_down(v, start, n);
    }
    for (int64_t end = n - 1; end > 0; end--) {
        int64_t tmp = v[0];
        v[0] = v[end];
        v[end] = tmp;
        sift_down(v, 0, end);
    }
    int64_t acc = 17;
    for (int64_t j = 0; j < n; j++) {
        acc = (acc * 31 + (v[j] & 65535)) & 1073741823LL;
    }
    printf("CHECKSUM=%lld\n", (long long)acc);
    free(v);
    return 0;
}
