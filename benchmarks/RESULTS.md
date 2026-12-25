# Vela Benchmark Results

Comparison between **Vela**, **C (GCC -O3)**, **Rust (opt-level=3, LTO)**, **Go (1.26)**, and **Zig (ReleaseFast)** across 10 comprehensive workloads.

* Runs: 5 (Warmup: 2) | Direct timing via `time.perf_counter()`; Peak RSS via GNU `time -v` / `/proc/pid/status` `VmHWM`. All binaries stripped.

### Mandelbrot (CPU & Tight Loops)

*2000x2000 Mandelbrot escape sum (50 max iters) - floating-point & loop optimization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `159.9 ms` | `161.6 ms ± 3.4 ms` | 0.230s | 1.8 MB | 14.1 KB | 137.0 ms | 1.00x (fastest) |
| **RUST** | `251.5 ms` | `236.2 ms ± 35.1 ms` | 0.240s | 2.2 MB | 331.9 KB | 1.806 s | 1.57x |
| **GO** | `256.7 ms` | `257.5 ms ± 4.8 ms` | 0.240s | 2.2 MB | 1.52 MB | 82.6 ms | 1.61x |
| **ZIG** | `249.6 ms` | `237.8 ms ± 33.5 ms` | 0.240s | 2.1 MB | 5.6 KB | 201.6 ms | 1.56x |
| **VELA** | `250.2 ms` | `221.3 ms ± 46.5 ms` | 0.200s | 1.8 MB | 14.1 KB | 195.6 ms | 1.56x |

### Binary Trees (Memory Lifecycles)

*Millions of short-lived nodes (depth 16) - Region bulk free vs GC vs RAII vs Arena*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `295.7 ms` | `287.0 ms ± 38.9 ms` | 0.300s | 9.6 MB | 26.1 KB | 241.4 ms | 2.34x |
| **RUST** | `350.6 ms` | `354.5 ms ± 35.6 ms` | 0.360s | 10.1 MB | 332.0 KB | 1.789 s | 2.78x |
| **GO** | `554.1 ms` | `571.3 ms ± 143.0 ms` | 1.260s | 18.2 MB | 1.52 MB | 106.5 ms | 4.39x |
| **ZIG** | `315.4 ms` | `297.2 ms ± 36.9 ms` | 0.230s | 8.0 MB | 185.2 KB | 1.908 s | 2.50x |
| **VELA** | `126.2 ms` | `131.7 ms ± 27.0 ms` | 0.130s | 7.7 MB | 22.1 KB | 295.0 ms | 1.00x (fastest) |

### Token Ring (Concurrency & Tasks)

*4 concurrent workers passing a token 100,000 times - channel latency & context switching*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `491.8 ms` | `529.0 ms ± 69.6 ms` | 0.480s | 1.6 MB | 14.1 KB | 123.1 ms | 14.45x |
| **RUST** | `492.0 ms` | `502.2 ms ± 59.2 ms` | 0.500s | 2.3 MB | 394.8 KB | 2.009 s | 14.45x |
| **GO** | `34.0 ms` | `34.5 ms ± 3.5 ms` | 0.030s | 2.2 MB | 1.53 MB | 104.9 ms | 1.00x (fastest) |
| **ZIG** | `485.1 ms` | `475.4 ms ± 33.8 ms` | 0.480s | 2.9 MB | 184.6 KB | 2.079 s | 14.25x |
| **VELA** | `539.0 ms` | `515.4 ms ± 87.3 ms` | 0.540s | 1.8 MB | 30.2 KB | 606.0 ms | 15.84x |

### Quicksort (Contiguous Slices)

*In-place quicksort of 2,500,000 64-bit integers - array indexing, swapping & cache lines*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `233.9 ms` | `227.4 ms ± 15.0 ms` | 0.220s | 20.7 MB | 14.1 KB | 169.2 ms | 1.14x |
| **RUST** | `219.3 ms` | `196.4 ms ± 54.4 ms` | 0.200s | 21.1 MB | 332.0 KB | 1.761 s | 1.07x |
| **GO** | `205.6 ms` | `214.6 ms ± 20.2 ms` | 0.200s | 21.3 MB | 1.52 MB | 91.5 ms | 1.00x (fastest) |
| **ZIG** | `212.9 ms` | `211.6 ms ± 14.1 ms` | 0.170s | 21.0 MB | 182.6 KB | 1.930 s | 1.04x |
| **VELA** | `248.9 ms` | `247.1 ms ± 13.0 ms` | 0.230s | 20.6 MB | 14.1 KB | 217.2 ms | 1.21x |

### Prime Sieve (Flat Memory Access)

*Sieve of Eratosthenes up to 30,000,000 - flat boolean buffer stride traversal*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `164.4 ms` | `164.4 ms ± 15.6 ms` | 0.140s | 30.0 MB | 14.1 KB | 79.6 ms | 1.58x |
| **RUST** | `104.1 ms` | `126.3 ms ± 39.9 ms` | 0.160s | 30.6 MB | 331.1 KB | 1.809 s | 1.00x (fastest) |
| **GO** | `136.1 ms` | `142.5 ms ± 14.9 ms` | 0.130s | 30.9 MB | 1.52 MB | 110.2 ms | 1.31x |
| **ZIG** | `134.0 ms` | `127.9 ms ± 38.9 ms` | 0.150s | 30.4 MB | 182.5 KB | 2.031 s | 1.29x |
| **VELA** | `180.2 ms` | `168.9 ms ± 31.8 ms` | 0.140s | 30.0 MB | 14.1 KB | 209.9 ms | 1.73x |

### Hash Map (Hashing & Lookups)

*5,000,000 random inserts/lookups over 200,000 keys - collision probing & map resizing*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `131.8 ms` | `122.7 ms ± 23.0 ms` | 0.130s | 19.5 MB | 14.1 KB | 133.1 ms | 1.00x (fastest) |
| **RUST** | `144.2 ms` | `125.5 ms ± 29.6 ms` | 0.120s | 8.8 MB | 342.8 KB | 2.027 s | 1.09x |
| **GO** | `174.1 ms` | `172.0 ms ± 14.0 ms` | 0.160s | 8.7 MB | 1.52 MB | 97.8 ms | 1.32x |
| **ZIG** | `135.7 ms` | `128.3 ms ± 29.6 ms` | 0.120s | 8.3 MB | 184.2 KB | 2.062 s | 1.03x |
| **VELA** | `175.5 ms` | `178.1 ms ± 22.6 ms` | 0.130s | 16.3 MB | 18.1 KB | 327.3 ms | 1.33x |

### HTTP Web Server (Networking & Web I/O)

*Minimal concurrent HTTP/1.1 JSON & health endpoints across 4 worker threads (2,000 reqs/run)*

| Language | Throughput (RPS) | P95 Latency | 2000 Reqs Time | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | **43,807 req/s** | 0.12 ms | 45.7 ms | 1.7 MB | 14.1 KB | 161.3 ms | 1.60x |
| **RUST** | **41,969 req/s** | 0.13 ms | 47.7 ms | 2.3 MB | 363.1 KB | 2.066 s | 1.67x |
| **GO** | **20,653 req/s** | 0.29 ms | 96.8 ms | 14.2 MB | 5.55 MB | 3.307 s | 3.40x |
| **ZIG** | **70,215 req/s** | 0.08 ms | 28.5 ms | 3.1 MB | 183.6 KB | 2.013 s | 1.00x (fastest) |
| **VELA** | **35,861 req/s** | 0.15 ms | 55.8 ms | 3.3 MB | 222.3 KB | 2.793 s | 1.96x |

### N-Body Simulation (Vector Math & Physics)

*Symplectic orbital simulation of 5 celestial bodies over 5,000,000 steps - pure double-precision vector math*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `211.9 ms` | `202.7 ms ± 33.3 ms` | 0.230s | 1.6 MB | 14.1 KB | 168.7 ms | 1.13x |
| **RUST** | `186.9 ms` | `198.5 ms ± 16.1 ms` | 0.210s | 2.0 MB | 334.5 KB | 1.795 s | 1.00x (fastest) |
| **GO** | `310.3 ms` | `320.8 ms ± 33.3 ms` | 0.310s | 2.1 MB | 1.52 MB | 82.9 ms | 1.66x |
| **ZIG** | `216.3 ms` | `205.3 ms ± 18.9 ms` | 0.180s | 1.9 MB | 9.1 KB | 241.6 ms | 1.16x |
| **VELA** | `708.2 ms` | `703.8 ms ± 36.7 ms` | 0.710s | 2.2 MB | 14.1 KB | 264.1 ms | 3.79x |

### Matrix Multiplication (Memory & Cache Locality)

*Dense double matrix multiply N=1000 (1 billion inner ops) - contiguous stride cache locality & loop vectorization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `150.8 ms` | `170.6 ms ± 32.6 ms` | 0.210s | 24.4 MB | 14.1 KB | 99.1 ms | 1.00x (fastest) |
| **RUST** | `233.4 ms` | `235.8 ms ± 36.4 ms` | 0.200s | 24.8 MB | 331.7 KB | 1.798 s | 1.55x |
| **GO** | `556.7 ms` | `534.3 ms ± 61.0 ms` | 0.480s | 25.5 MB | 1.52 MB | 60.4 ms | 3.69x |
| **ZIG** | `315.6 ms` | `313.9 ms ± 4.2 ms` | 0.340s | 24.4 MB | 6.4 KB | 229.3 ms | 2.09x |
| **VELA** | `688.5 ms` | `684.5 ms ± 37.6 ms` | 0.680s | 24.4 MB | 18.1 KB | 276.1 ms | 4.56x |

### Sharded Ledger (SafeBlocks) (Fine-Grained R/W Locking)

*256 sharded rwlock accounts across 4 workers (500k ops: 80% parallel reads, 20% deadlock-free sorted transfers)*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `24.2 ms` | `24.1 ms ± 978.2 µs` | 0.070s | 1.6 MB | 14.1 KB | 88.9 ms | 1.43x |
| **RUST** | `16.9 ms` | `16.9 ms ± 469.7 µs` | 0.040s | 2.3 MB | 360.5 KB | 1.995 s | 1.00x (fastest) |
| **GO** | `23.3 ms` | `23.7 ms ± 1.4 ms` | 0.030s | 2.2 MB | 1.54 MB | 191.1 ms | 1.37x |
| **ZIG** | `25.4 ms` | `25.4 ms ± 896.0 µs` | 0.060s | 2.9 MB | 184.1 KB | 2.042 s | 1.50x |
| **VELA** | `28.6 ms` | `28.1 ms ± 1.5 ms` | 0.090s | 2.1 MB | 30.2 KB | 468.3 ms | 1.69x |

