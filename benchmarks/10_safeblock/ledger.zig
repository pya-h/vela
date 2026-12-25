const std = @import("std");
extern "c" fn printf(format: [*:0]const u8, ...) c_int;

const pthread_rwlock_t = extern struct { __data: [56]u8 align(8) = @splat(0) };

extern "c" fn pthread_rwlock_init(lock: *pthread_rwlock_t, attr: ?*anyopaque) c_int;
extern "c" fn pthread_rwlock_rdlock(lock: *pthread_rwlock_t) c_int;
extern "c" fn pthread_rwlock_wrlock(lock: *pthread_rwlock_t) c_int;
extern "c" fn pthread_rwlock_unlock(lock: *pthread_rwlock_t) c_int;
extern "c" fn pthread_rwlock_destroy(lock: *pthread_rwlock_t) c_int;

const NUM_ACCOUNTS: usize = 256;
const INITIAL_BALANCE: i64 = 10000;
const NUM_WORKERS: usize = 4;
const OPS_PER_WORKER: usize = 125000;

const Account = struct {
    lock: pthread_rwlock_t = .{},
    balance: i64 = INITIAL_BALANCE,
    tx_count: i64 = 0,
};

var ledger: [NUM_ACCOUNTS]Account = undefined;

const WorkerArg = struct {
    id: usize,
    reads: i64 = 0,
};

inline fn lcgNext(seed: *i64) i64 {
    seed.* = @rem(seed.* * 1103515245 + 12345, 2147483648);
    return seed.*;
}

fn worker(arg: *WorkerArg) void {
    var seed: i64 = @rem(123456789 + @as(i64, @intCast(arg.id)) * 987654321, 2147483648);
    var reads: i64 = 0;
    var checksum: i64 = 0;

    var step: usize = 0;
    while (step < OPS_PER_WORKER) : (step += 1) {
        _ = lcgNext(&seed);
        const op = @rem(seed, 5);
        const src_idx: usize = @intCast(@rem(@divTrunc(seed, 8), @as(i64, NUM_ACCOUNTS)));
        if (op == 0) {
            _ = lcgNext(&seed);
            const dst_idx: usize = @intCast(@rem(@divTrunc(seed, 8), @as(i64, NUM_ACCOUNTS)));
            const amt = @rem(seed, 7) + 1;
            if (src_idx == dst_idx) {
                _ = pthread_rwlock_wrlock(&ledger[src_idx].lock);
                if (ledger[src_idx].balance >= amt) {
                    ledger[src_idx].balance -= amt;
                    ledger[src_idx].balance += amt;
                    ledger[src_idx].tx_count += 2;
                }
                _ = pthread_rwlock_unlock(&ledger[src_idx].lock);
            } else {
                const first = if (src_idx < dst_idx) src_idx else dst_idx;
                const second = if (src_idx < dst_idx) dst_idx else src_idx;
                _ = pthread_rwlock_wrlock(&ledger[first].lock);
                _ = pthread_rwlock_wrlock(&ledger[second].lock);
                if (ledger[src_idx].balance >= amt) {
                    ledger[src_idx].balance -= amt;
                    ledger[dst_idx].balance += amt;
                    ledger[src_idx].tx_count += 1;
                    ledger[dst_idx].tx_count += 1;
                }
                _ = pthread_rwlock_unlock(&ledger[second].lock);
                _ = pthread_rwlock_unlock(&ledger[first].lock);
            }
        } else {
            _ = pthread_rwlock_rdlock(&ledger[src_idx].lock);
            checksum += ledger[src_idx].balance;
            _ = pthread_rwlock_unlock(&ledger[src_idx].lock);
            reads += 1;
        }
    }

    arg.reads = if (checksum < 0) -1 else reads;
}

pub fn main() !void {
    for (0..NUM_ACCOUNTS) |i| {
        ledger[i] = .{};
        _ = pthread_rwlock_init(&ledger[i].lock, null);
    }
    var threads: [NUM_WORKERS]std.Thread = undefined;
    var args: [NUM_WORKERS]WorkerArg = undefined;

    for (0..NUM_WORKERS) |i| {
        args[i] = .{ .id = i };
        threads[i] = try std.Thread.spawn(.{}, worker, .{&args[i]});
    }

    var total_reads: i64 = 0;
    for (0..NUM_WORKERS) |i| {
        threads[i].join();
        total_reads += args[i].reads;
    }

    var total_balance: i64 = 0;
    for (0..NUM_ACCOUNTS) |i| {
        _ = pthread_rwlock_rdlock(&ledger[i].lock);
        total_balance += ledger[i].balance;
        _ = pthread_rwlock_unlock(&ledger[i].lock);
        _ = pthread_rwlock_destroy(&ledger[i].lock);
    }

    _ = printf("ledger conserved: %ld ops: %d reads: %ld\n", total_balance, @as(c_int, @intCast(NUM_WORKERS * OPS_PER_WORKER)), total_reads);
}
