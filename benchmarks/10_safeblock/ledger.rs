use std::sync::{Arc, RwLock};
use std::thread;

const NUM_ACCOUNTS: usize = 256;
const INITIAL_BALANCE: i64 = 10000;
const NUM_WORKERS: i64 = 4;
const OPS_PER_WORKER: i64 = 125000;

struct Account {
    balance: i64,
    tx_count: i64,
}

fn lcg_next(seed: &mut i64) -> i64 {
    *seed = (*seed * 1103515245 + 12345) % 2147483648;
    *seed
}

fn main() {
    let ledger: Arc<Vec<RwLock<Account>>> = Arc::new(
        (0..NUM_ACCOUNTS)
            .map(|_| {
                RwLock::new(Account {
                    balance: INITIAL_BALANCE,
                    tx_count: 0,
                })
            })
            .collect(),
    );

    let mut handles = Vec::with_capacity(NUM_WORKERS as usize);
    for id in 0..NUM_WORKERS {
        let shared = Arc::clone(&ledger);
        handles.push(thread::spawn(move || {
            let mut seed = (123456789 + id * 987654321) % 2147483648;
            let mut reads = 0i64;
            let mut checksum = 0i64;

            for _ in 0..OPS_PER_WORKER {
                lcg_next(&mut seed);
                let op = seed % 5;
                let src_idx = ((seed / 8) % NUM_ACCOUNTS as i64) as usize;
                if op == 0 {
                    lcg_next(&mut seed);
                    let dst_idx = ((seed / 8) % NUM_ACCOUNTS as i64) as usize;
                    let amt = (seed % 7) + 1;
                    if src_idx == dst_idx {
                        let mut src = shared[src_idx].write().unwrap();
                        if src.balance >= amt {
                            src.balance -= amt;
                            src.balance += amt;
                            src.tx_count += 2;
                        }
                    } else if src_idx < dst_idx {
                        let mut src = shared[src_idx].write().unwrap();
                        let mut dst = shared[dst_idx].write().unwrap();
                        if src.balance >= amt {
                            src.balance -= amt;
                            dst.balance += amt;
                            src.tx_count += 1;
                            dst.tx_count += 1;
                        }
                    } else {
                        let mut dst = shared[dst_idx].write().unwrap();
                        let mut src = shared[src_idx].write().unwrap();
                        if src.balance >= amt {
                            src.balance -= amt;
                            dst.balance += amt;
                            src.tx_count += 1;
                            dst.tx_count += 1;
                        }
                    }
                } else {
                    let acc = shared[src_idx].read().unwrap();
                    checksum += acc.balance;
                    reads += 1;
                }
            }

            if checksum < 0 {
                -1
            } else {
                reads
            }
        }));
    }

    let mut total_reads = 0i64;
    for h in handles {
        total_reads += h.join().unwrap();
    }

    let mut total_balance = 0i64;
    for acct in ledger.iter() {
        total_balance += acct.read().unwrap().balance;
    }

    println!(
        "ledger conserved: {} ops: {} reads: {}",
        total_balance,
        NUM_WORKERS * OPS_PER_WORKER,
        total_reads
    );
}
