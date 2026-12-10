/* 基准：小数组插入排序（与 sort_small.man 同算法） */
#include <stdint.h>
#include <stdbool.h>

static int64_t a[64];

int main(void) {
    int64_t acc = 0;
    for (int64_t pass = 0; pass < 44000; pass++) {
        for (int64_t i = 0; i < 64; i++) a[i] = (i * 31 + pass * 17) % 97;

        for (int64_t k = 1; k < 64; k++) {
            int64_t key = a[k];
            int64_t j = k - 1;
            bool go = true;
            while (go) {
                if (j < 0) go = false;
                else if (a[j] > key) { a[j + 1] = a[j]; j--; }
                else go = false;
            }
            a[j + 1] = key;
        }
        acc += a[0];
    }
    return (int)(acc & 0xff);
}
