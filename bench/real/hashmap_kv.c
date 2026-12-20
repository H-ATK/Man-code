/* 真实负载 2/6：HashMap 读写混合（与 hashmap_kv.man 同逻辑、同数据、同校验和）
 * C 基线用开放寻址线性探测 + 墓碑的简单 i64→i64 表（表长 2^21）；与 Man 内建 HashMap 的
 * 内部实现/容量增长策略不同，但插入/覆盖/查询/删除的**逻辑语义**一致 → 校验和逐位相同。
 * 编译：clang -O2 -o hashmap_kv hashmap_kv.c
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define CAP (1u << 21)
#define MASK 1048575LL

static int64_t *keys;
static int64_t *vals;
static unsigned char *state; /* 0=empty, 1=used, 2=tombstone */

static uint32_t slot_of(int64_t key) {
    uint64_t h = (uint64_t)key * 11400714819323198485ull;
    return (uint32_t)(h >> 43) & (CAP - 1);
}

static void insert(int64_t key, int64_t val) {
    uint32_t i = slot_of(key);
    for (;;) {
        if (state[i] == 0) {
            state[i] = 1;
            keys[i] = key;
            vals[i] = val;
            return;
        }
        if (state[i] == 1 && keys[i] == key) {
            vals[i] = val;
            return;
        }
        i = (i + 1) & (CAP - 1);
    }
}

static int find(int64_t key) {
    uint32_t i = slot_of(key);
    for (;;) {
        if (state[i] == 0) return -1;
        if (state[i] == 1 && keys[i] == key) return (int)i;
        i = (i + 1) & (CAP - 1);
    }
}

static int contains(int64_t key) { return find(key) >= 0; }

static int64_t get(int64_t key) {
    int i = find(key);
    if (i < 0) return 0;
    return vals[i];
}

static int remove_key(int64_t key) {
    int i = find(key);
    if (i < 0) return 0;
    state[i] = 2;
    return 1;
}

int main(void) {
    keys = (int64_t *)malloc(sizeof(int64_t) * CAP);
    vals = (int64_t *)malloc(sizeof(int64_t) * CAP);
    state = (unsigned char *)calloc(CAP, 1);
    if (!keys || !vals || !state) return 1;
    const int64_t n = 320000;
    int64_t x = 9;
    for (int64_t i = 0; i < n; i++) {
        x = (x * 1103515245LL + 12345LL) & 2147483647LL;
        insert(x & MASK, i);
    }
    int64_t acc = 3;
    for (int64_t j = 0; j < 640000; j++) {
        x = (x * 1103515245LL + 12345LL) & 2147483647LL;
        int64_t key = x & MASK;
        if (contains(key)) {
            int64_t v = get(key);
            acc = (acc * 31 + (v & 65535)) & 1073741823LL;
        } else {
            acc = (acc * 31 + 7) & 1073741823LL;
        }
        if (j % 8 == 0) {
            if (remove_key(key)) {
                acc = (acc + 5) & 1073741823LL;
            }
        }
    }
    int64_t len = 0;
    for (uint32_t i = 0; i < CAP; i++) {
        if (state[i] == 1) len++;
    }
    acc = (acc + len) & 1073741823LL;
    printf("CHECKSUM=%lld\n", (long long)acc);
    free(keys);
    free(vals);
    free(state);
    return 0;
}
