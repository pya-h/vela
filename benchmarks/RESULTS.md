# Vela Benchmark Results

Comparison between **Vela**, **C (GCC -O3)**, **Rust (opt-level=3, LTO)**, **Go (1.26)**, and **Zig (ReleaseFast)** across 10 comprehensive workloads.

* Runs: 7 (Warmup: 2) | Direct timing via `time.perf_counter()`; Peak RSS via GNU `time -v` / `/proc/pid/status` `VmHWM`. All binaries stripped.

### Mandelbrot (CPU & Tight Loops)

*2000x2000 Mandelbrot escape sum (50 max iters) - floating-point & loop optimization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `181.6 ms` | `179.9 ms ± 21.1 ms` | 0.180s | 1.6 MB | 14.1 KB | 160.1 ms | 1.04x |
| **RUST** | `198.3 ms` | `198.5 ms ± 22.4 ms` | 0.210s | 2.0 MB | 331.9 KB | 1.941 s | 1.14x |
| **GO** | `178.4 ms` | `188.0 ms ± 19.1 ms` | 0.210s | 2.2 MB | 1.52 MB | 504.1 ms | 1.02x |
| **ZIG** | `193.9 ms` | `192.0 ms ± 23.0 ms` | 0.190s | 1.9 MB | 5.6 KB | 358.5 ms | 1.11x |
| **VELA** | `174.7 ms` | `180.1 ms ± 14.2 ms` | 0.170s | 1.6 MB | 14.1 KB | 190.8 ms | 1.00x (fastest) |

### Binary Trees (Memory Lifecycles)

*Millions of short-lived nodes (depth 16) - Region bulk free vs GC vs RAII vs Arena*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `245.9 ms` | `248.2 ms ± 21.2 ms` | 0.250s | 9.6 MB | 26.1 KB | 173.8 ms | 2.45x |
| **RUST** | `281.4 ms` | `281.4 ms ± 23.5 ms` | 0.260s | 9.9 MB | 332.0 KB | 1.717 s | 2.81x |
| **GO** | `749.3 ms` | `764.0 ms ± 61.4 ms` | 1.630s | 17.7 MB | 1.52 MB | 32.9 ms | 7.48x |
| **ZIG** | `247.3 ms` | `258.9 ms ± 23.8 ms` | 0.240s | 8.0 MB | 185.2 KB | 1.900 s | 2.47x |
| **VELA** | `100.2 ms` | `104.4 ms ± 16.6 ms` | 0.120s | 7.7 MB | 22.1 KB | 207.0 ms | 1.00x (fastest) |

### Token Ring (Concurrency & Tasks)

*4 concurrent workers passing a token 100,000 times - channel latency & context switching*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `598.3 ms` | `543.0 ms ± 127.3 ms` | 0.400s | 1.6 MB | 14.1 KB | 86.1 ms | 15.45x |
| **RUST** | `504.7 ms` | `526.2 ms ± 49.8 ms` | 0.580s | 2.2 MB | 394.8 KB | 1.832 s | 13.03x |
| **GO** | `38.7 ms` | `39.7 ms ± 4.3 ms` | 0.030s | 2.2 MB | 1.53 MB | 80.8 ms | 1.00x (fastest) |
| **ZIG** | `586.7 ms` | `530.5 ms ± 132.3 ms` | 0.550s | 2.8 MB | 184.6 KB | 1.799 s | 15.15x |
| **VELA** | `41.2 ms` | `49.8 ms ± 15.4 ms` | 0.220s | 1.8 MB | 34.3 KB | 403.7 ms | 1.06x |

### Quicksort (Contiguous Slices)

*In-place quicksort of 2,500,000 64-bit integers - array indexing, swapping & cache lines*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `178.7 ms` | `184.1 ms ± 21.6 ms` | 0.180s | 20.7 MB | 14.1 KB | 131.3 ms | 1.21x |
| **RUST** | `154.8 ms` | `158.5 ms ± 21.4 ms` | 0.160s | 21.0 MB | 332.0 KB | 1.677 s | 1.05x |
| **GO** | `191.0 ms` | `195.4 ms ± 22.5 ms` | 0.200s | 21.4 MB | 1.52 MB | 33.5 ms | 1.30x |
| **ZIG** | `147.2 ms` | `160.6 ms ± 22.3 ms` | 0.150s | 21.0 MB | 182.6 KB | 1.796 s | 1.00x (fastest) |
| **VELA** | `170.2 ms` | `174.5 ms ± 12.1 ms` | 0.200s | 20.5 MB | 14.1 KB | 134.4 ms | 1.16x |

### Prime Sieve (Flat Memory Access)

*Sieve of Eratosthenes up to 30,000,000 - flat boolean buffer stride traversal*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `108.8 ms` | `116.2 ms ± 18.9 ms` | 0.100s | 29.8 MB | 14.1 KB | 65.7 ms | 1.00x (fastest) |
| **RUST** | `109.5 ms` | `109.2 ms ± 10.7 ms` | 0.120s | 30.6 MB | 331.1 KB | 1.711 s | 1.01x |
| **GO** | `132.8 ms` | `132.3 ms ± 20.3 ms` | 0.100s | 31.0 MB | 1.52 MB | 34.7 ms | 1.22x |
| **ZIG** | `118.1 ms` | `113.3 ms ± 15.0 ms` | 0.100s | 30.3 MB | 182.5 KB | 1.833 s | 1.09x |
| **VELA** | `148.8 ms` | `145.9 ms ± 28.2 ms` | 0.120s | 30.0 MB | 14.1 KB | 132.0 ms | 1.37x |

### Hash Map (Hashing & Lookups)

*5,000,000 random inserts/lookups over 200,000 keys - collision probing & map resizing*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `70.3 ms` | `90.6 ms ± 30.3 ms` | 0.090s | 19.3 MB | 14.1 KB | 79.1 ms | 1.00x (fastest) |
| **RUST** | `70.6 ms` | `82.3 ms ± 20.9 ms` | 0.070s | 8.6 MB | 342.8 KB | 1.731 s | 1.00x (fastest) |
| **GO** | `119.3 ms` | `112.3 ms ± 20.8 ms` | 0.090s | 8.7 MB | 1.52 MB | 36.3 ms | 1.70x |
| **ZIG** | `73.9 ms` | `78.1 ms ± 13.8 ms` | 0.080s | 8.3 MB | 184.2 KB | 1.954 s | 1.05x |
| **VELA** | `93.3 ms` | `96.4 ms ± 14.1 ms` | 0.080s | 16.3 MB | 18.1 KB | 166.1 ms | 1.33x |

### HTTP Web Server (Networking & Web I/O)

*Minimal concurrent HTTP/1.1 JSON & health endpoints across 4 worker threads (2,000 reqs/run)*

| Language | Throughput (RPS) | P95 Latency | 2000 Reqs Time | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | **30,022 req/s** | 0.18 ms | 66.6 ms | 1.7 MB | 14.1 KB | 64.4 ms | 1.07x |
| **RUST** | **32,193 req/s** | 0.17 ms | 62.1 ms | 2.3 MB | 363.1 KB | 2.015 s | 1.00x (fastest) |
| **GO** | **15,982 req/s** | 0.36 ms | 125.1 ms | 14.0 MB | 5.55 MB | 152.6 ms | 2.01x |
| **ZIG** | **29,596 req/s** | 0.19 ms | 67.6 ms | 3.0 MB | 183.6 KB | 1.880 s | 1.09x |
| **VELA** | **28,348 req/s** | 0.22 ms | 70.5 ms | 3.3 MB | 238.4 KB | 3.107 s | 1.14x |

### N-Body Simulation (Vector Math & Physics)

*Symplectic orbital simulation of 5 celestial bodies over 5,000,000 steps - pure double-precision vector math*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `202.0 ms` | `188.1 ms ± 22.5 ms` | 0.230s | 1.6 MB | 14.1 KB | 112.4 ms | 1.39x |
| **RUST** | `145.2 ms` | `153.9 ms ± 17.8 ms` | 0.160s | 2.0 MB | 334.5 KB | 1.723 s | 1.00x (fastest) |
| **GO** | `283.9 ms` | `296.5 ms ± 24.5 ms` | 0.290s | 2.2 MB | 1.52 MB | 30.4 ms | 1.96x |
| **ZIG** | `145.2 ms` | `165.8 ms ± 30.9 ms` | 0.140s | 1.9 MB | 9.1 KB | 186.2 ms | 1.00x (fastest) |
| **VELA** | `164.0 ms` | `171.9 ms ± 16.7 ms` | 0.160s | 1.6 MB | 18.1 KB | 139.0 ms | 1.13x |

### Matrix Multiplication (Memory & Cache Locality)

*Dense double matrix multiply N=1000 (1 billion inner ops) - contiguous stride cache locality & loop vectorization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `163.0 ms` | `160.7 ms ± 24.0 ms` | 0.160s | 24.1 MB | 14.1 KB | 46.5 ms | 1.01x |
| **RUST** | `178.2 ms` | `167.8 ms ± 26.1 ms` | 0.140s | 24.8 MB | 331.7 KB | 1.728 s | 1.10x |
| **GO** | `491.3 ms` | `484.1 ms ± 18.7 ms` | 0.460s | 25.2 MB | 1.52 MB | 62.1 ms | 3.04x |
| **ZIG** | `241.3 ms` | `266.3 ms ± 54.0 ms` | 0.250s | 24.4 MB | 6.4 KB | 103.8 ms | 1.49x |
| **VELA** | `161.7 ms` | `173.2 ms ± 23.2 ms` | 0.160s | 24.2 MB | 18.1 KB | 200.7 ms | 1.00x (fastest) |

### Sharded Ledger (SafeBlocks) (Fine-Grained R/W Locking)

*256 sharded rwlock accounts across 4 workers (500k ops: 80% parallel reads, 20% deadlock-free sorted transfers)*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `23.0 ms` | `22.8 ms ± 1.9 ms` | 0.060s | 1.6 MB | 14.1 KB | 45.8 ms | 1.61x |
| **RUST** | `14.3 ms` | `13.5 ms ± 3.0 ms` | 0.030s | 2.2 MB | 360.5 KB | 1.814 s | 1.00x (fastest) |
| **GO** | `21.4 ms` | `21.3 ms ± 478.3 µs` | 0.040s | 2.4 MB | 1.54 MB | 59.4 ms | 1.50x |
| **ZIG** | `25.2 ms` | `24.8 ms ± 1.1 ms` | 0.070s | 2.7 MB | 184.1 KB | 1.897 s | 1.76x |
| **VELA** | `15.7 ms` | `14.6 ms ± 2.4 ms` | 0.030s | 1.9 MB | 34.3 KB | 439.4 ms | 1.10x |

