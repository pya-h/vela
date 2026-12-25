#include <stdio.h>
#include <stdint.h>
#include <pthread.h>

#define NUM_ACCOUNTS 256
#define INITIAL_BALANCE 10000
#define NUM_WORKERS 4
#define OPS_PER_WORKER 125000

typedef struct {
    pthread_rwlock_t lock;
    int64_t balance;
    int64_t tx_count;
} Account;

static Account ledger[NUM_ACCOUNTS];

typedef struct {
    int id;
    int ops;
    int64_t reads;
} WorkerArg;

static int64_t lcg_next(int64_t *seed) {
    *seed = (*seed * 1103515245LL + 12345LL) % 2147483648LL;
    return *seed;
}

static void *worker(void *arg) {
    WorkerArg *w = (WorkerArg *)arg;
    int64_t seed = (123456789LL + (int64_t)w->id * 987654321LL) % 2147483648LL;
    int64_t reads = 0;
    int64_t checksum = 0;

    for (int step = 0; step < w->ops; step++) {
        lcg_next(&seed);
        int64_t op = seed % 5;
        int64_t src_idx = (seed / 8) % NUM_ACCOUNTS;
        if (op == 0) {
            lcg_next(&seed);
            int64_t dst_idx = (seed / 8) % NUM_ACCOUNTS;
            int64_t amt = (seed % 7) + 1;
            if (src_idx == dst_idx) {
                pthread_rwlock_wrlock(&ledger[src_idx].lock);
                if (ledger[src_idx].balance >= amt) {
                    ledger[src_idx].balance -= amt;
                    ledger[src_idx].balance += amt;
                    ledger[src_idx].tx_count += 2;
                }
                pthread_rwlock_unlock(&ledger[src_idx].lock);
            } else {
                int64_t first = src_idx < dst_idx ? src_idx : dst_idx;
                int64_t second = src_idx < dst_idx ? dst_idx : src_idx;
                pthread_rwlock_wrlock(&ledger[first].lock);
                pthread_rwlock_wrlock(&ledger[second].lock);
                if (ledger[src_idx].balance >= amt) {
                    ledger[src_idx].balance -= amt;
                    ledger[dst_idx].balance += amt;
                    ledger[src_idx].tx_count += 1;
                    ledger[dst_idx].tx_count += 1;
                }
                pthread_rwlock_unlock(&ledger[second].lock);
                pthread_rwlock_unlock(&ledger[first].lock);
            }
        } else {
            pthread_rwlock_rdlock(&ledger[src_idx].lock);
            checksum += ledger[src_idx].balance;
            pthread_rwlock_unlock(&ledger[src_idx].lock);
            reads += 1;
        }
    }

    w->reads = checksum < 0 ? -1 : reads;
    return NULL;
}

int main(void) {
    for (int i = 0; i < NUM_ACCOUNTS; i++) {
        pthread_rwlock_init(&ledger[i].lock, NULL);
        ledger[i].balance = INITIAL_BALANCE;
        ledger[i].tx_count = 0;
    }

    pthread_t th[NUM_WORKERS];
    WorkerArg args[NUM_WORKERS];
    for (int i = 0; i < NUM_WORKERS; i++) {
        args[i].id = i;
        args[i].ops = OPS_PER_WORKER;
        args[i].reads = 0;
        pthread_create(&th[i], NULL, worker, &args[i]);
    }

    int64_t total_reads = 0;
    for (int i = 0; i < NUM_WORKERS; i++) {
        pthread_join(th[i], NULL);
        total_reads += args[i].reads;
    }

    int64_t total_balance = 0;
    for (int i = 0; i < NUM_ACCOUNTS; i++) {
        pthread_rwlock_rdlock(&ledger[i].lock);
        total_balance += ledger[i].balance;
        pthread_rwlock_unlock(&ledger[i].lock);
        pthread_rwlock_destroy(&ledger[i].lock);
    }

    printf("ledger conserved: %ld ops: %d reads: %ld\n",
           (long)total_balance, NUM_WORKERS * OPS_PER_WORKER, (long)total_reads);
    return 0;
}
