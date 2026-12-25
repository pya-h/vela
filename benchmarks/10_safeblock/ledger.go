package main

import (
	"fmt"
	"sync"
)

const (
	numAccounts    = 256
	initialBalance = 10000
	numWorkers     = 4
	opsPerWorker   = 125000
)

type Account struct {
	mu      sync.RWMutex
	balance int64
	txCount int64
}

func lcgNext(seed *int64) int64 {
	*seed = (*seed*1103515245 + 12345) % 2147483648
	return *seed
}

func main() {
	ledger := make([]Account, numAccounts)
	for i := range ledger {
		ledger[i].balance = initialBalance
	}

	results := make([]int64, numWorkers)
	var wg sync.WaitGroup
	wg.Add(numWorkers)

	for id := 0; id < numWorkers; id++ {
		go func(wid int) {
			defer wg.Done()
			seed := (123456789 + int64(wid)*987654321) % 2147483648
			var reads int64
			var checksum int64

			for step := 0; step < opsPerWorker; step++ {
				lcgNext(&seed)
				op := seed % 5
				srcIdx := (seed / 8) % numAccounts
				if op == 0 {
					lcgNext(&seed)
					dstIdx := (seed / 8) % numAccounts
					amt := (seed % 7) + 1
					if srcIdx == dstIdx {
						ledger[srcIdx].mu.Lock()
						if ledger[srcIdx].balance >= amt {
							ledger[srcIdx].balance -= amt
							ledger[srcIdx].balance += amt
							ledger[srcIdx].txCount += 2
						}
						ledger[srcIdx].mu.Unlock()
					} else {
						first, second := srcIdx, dstIdx
						if second < first {
							first, second = second, first
						}
						ledger[first].mu.Lock()
						ledger[second].mu.Lock()
						if ledger[srcIdx].balance >= amt {
							ledger[srcIdx].balance -= amt
							ledger[dstIdx].balance += amt
							ledger[srcIdx].txCount++
							ledger[dstIdx].txCount++
						}
						ledger[second].mu.Unlock()
						ledger[first].mu.Unlock()
					}
				} else {
					ledger[srcIdx].mu.RLock()
					checksum += ledger[srcIdx].balance
					ledger[srcIdx].mu.RUnlock()
					reads++
				}
			}

			if checksum < 0 {
				results[wid] = -1
			} else {
				results[wid] = reads
			}
		}(id)
	}

	wg.Wait()

	var totalReads int64
	for _, r := range results {
		totalReads += r
	}

	var totalBalance int64
	for i := range ledger {
		ledger[i].mu.RLock()
		totalBalance += ledger[i].balance
		ledger[i].mu.RUnlock()
	}

	fmt.Printf("ledger conserved: %d ops: %d reads: %d\n",
		totalBalance, numWorkers*opsPerWorker, totalReads)
}
