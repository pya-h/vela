# Vela Benchmark Results

Comparison between **Vela**, **C (GCC -O3)**, **Rust (opt-level=3, LTO)**, **Go (1.26)**, and **Zig (ReleaseFast)** across 10 comprehensive workloads.

* Runs: 7 (Warmup: 2) | Direct timing via `time.perf_counter()`; Peak RSS via GNU `time -v` / `/proc/pid/status` `VmHWM`. All binaries stripped.

### Mandelbrot (CPU & Tight Loops)

*2000x2000 Mandelbrot escape sum (50 max iters) - floating-point & loop optimization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `160.9 ms` | `161.4 ms ± 3.1 ms` | 0.160s | 1.6 MB | 14.1 KB | 43.6 ms | 1.00x (fastest) |
| **RUST** | `176.4 ms` | `176.8 ms ± 2.8 ms` | 0.170s | 2.0 MB | 331.9 KB | 1.642 s | 1.10x |
| **GO** | `182.2 ms` | `182.3 ms ± 2.7 ms` | 0.170s | 2.0 MB | 1.52 MB | 42.4 ms | 1.13x |
| **ZIG** | `175.3 ms` | `174.6 ms ± 2.5 ms` | 0.170s | 1.9 MB | 5.6 KB | 86.8 ms | 1.09x |
| **VELA** | `173.4 ms` | `173.6 ms ± 1.6 ms` | 0.170s | 1.6 MB | 14.1 KB | 83.7 ms | 1.08x |

### Binary Trees (Memory Lifecycles)

*Millions of short-lived nodes (depth 16) - Region bulk free vs GC vs RAII vs Arena*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `232.9 ms` | `233.9 ms ± 3.7 ms` | 0.230s | 9.6 MB | 26.1 KB | 173.9 ms | 2.84x |
| **RUST** | `268.9 ms` | `268.5 ms ± 3.4 ms` | 0.260s | 10.0 MB | 332.0 KB | 1.630 s | 3.28x |
| **GO** | `321.5 ms` | `322.5 ms ± 7.1 ms` | 0.620s | 16.8 MB | 1.52 MB | 41.9 ms | 3.92x |
| **ZIG** | `247.2 ms` | `246.7 ms ± 3.1 ms` | 0.240s | 8.0 MB | 185.2 KB | 1.656 s | 3.02x |
| **VELA** | `82.0 ms` | `82.0 ms ± 1.7 ms` | 0.070s | 7.7 MB | 22.2 KB | 188.8 ms | 1.00x (fastest) |

### Token Ring (Concurrency & Tasks)

*4 concurrent workers passing a token 100,000 times - channel latency & context switching*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `249.1 ms` | `242.3 ms ± 34.0 ms` | 0.230s | 1.6 MB | 14.1 KB | 63.6 ms | 16.34x |
| **RUST** | `228.4 ms` | `238.7 ms ± 20.8 ms` | 0.220s | 2.5 MB | 394.8 KB | 1.774 s | 14.98x |
| **GO** | `15.2 ms` | `15.4 ms ± 881.6 µs` | 0.010s | 2.2 MB | 1.53 MB | 40.8 ms | 1.00x (fastest) |
| **ZIG** | `263.5 ms` | `256.0 ms ± 26.8 ms` | 0.200s | 2.9 MB | 184.6 KB | 1.601 s | 17.29x |
| **VELA** | `31.3 ms` | `31.8 ms ± 1.4 ms` | 0.110s | 1.8 MB | 34.3 KB | 372.2 ms | 2.05x |

### Quicksort (Contiguous Slices)

*In-place quicksort of 2,500,000 64-bit integers - array indexing, swapping & cache lines*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `162.2 ms` | `162.2 ms ± 5.0 ms` | 0.150s | 20.5 MB | 14.1 KB | 80.7 ms | 1.13x |
| **RUST** | `146.1 ms` | `145.7 ms ± 2.3 ms` | 0.130s | 21.1 MB | 332.0 KB | 1.617 s | 1.01x |
| **GO** | `170.8 ms` | `172.3 ms ± 2.8 ms` | 0.160s | 21.8 MB | 1.52 MB | 39.5 ms | 1.19x |
| **ZIG** | `144.0 ms` | `144.5 ms ± 3.2 ms` | 0.130s | 21.0 MB | 182.6 KB | 1.598 s | 1.00x (fastest) |
| **VELA** | `169.1 ms` | `168.9 ms ± 2.1 ms` | 0.150s | 20.5 MB | 14.2 KB | 122.9 ms | 1.17x |

### Prime Sieve (Flat Memory Access)

*Sieve of Eratosthenes up to 30,000,000 - flat boolean buffer stride traversal*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `100.5 ms` | `99.4 ms ± 4.1 ms` | 0.080s | 29.8 MB | 14.1 KB | 52.2 ms | 1.00x (fastest) |
| **RUST** | `102.2 ms` | `99.9 ms ± 5.7 ms` | 0.090s | 30.6 MB | 331.1 KB | 1.636 s | 1.02x |
| **GO** | `106.8 ms` | `107.5 ms ± 4.6 ms` | 0.100s | 31.1 MB | 1.52 MB | 38.1 ms | 1.06x |
| **ZIG** | `104.0 ms` | `102.9 ms ± 4.1 ms` | 0.090s | 30.3 MB | 182.5 KB | 1.614 s | 1.03x |
| **VELA** | `126.2 ms` | `125.2 ms ± 4.4 ms` | 0.120s | 30.0 MB | 14.1 KB | 95.0 ms | 1.26x |

### Hash Map (Hashing & Lookups)

*5,000,000 random inserts/lookups over 200,000 keys - collision probing & map resizing*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `66.5 ms` | `67.4 ms ± 3.1 ms` | 0.060s | 19.4 MB | 14.1 KB | 70.7 ms | 1.05x |
| **RUST** | `72.4 ms` | `72.5 ms ± 2.0 ms` | 0.060s | 8.7 MB | 342.8 KB | 1.732 s | 1.14x |
| **GO** | `87.1 ms` | `87.5 ms ± 2.6 ms` | 0.070s | 8.8 MB | 1.52 MB | 38.1 ms | 1.37x |
| **ZIG** | `70.2 ms` | `69.7 ms ± 1.2 ms` | 0.060s | 8.3 MB | 184.2 KB | 1.681 s | 1.11x |
| **VELA** | `63.5 ms` | `64.2 ms ± 2.6 ms` | 0.060s | 5.9 MB | 18.2 KB | 172.8 ms | 1.00x (fastest) |

### HTTP Web Server (Networking & Web I/O)

*Minimal concurrent HTTP/1.1 JSON & health endpoints across 4 worker threads (2,000 reqs/run)*

| Language | Throughput (RPS) | P95 Latency | 2000 Reqs Time | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | **113,788 req/s** | 0.05 ms | 17.6 ms | 1.7 MB | 14.1 KB | 65.0 ms | 1.04x |
| **RUST** | **118,652 req/s** | 0.05 ms | 16.9 ms | 2.3 MB | 363.1 KB | 1.804 s | 1.00x (fastest) |
| **GO** | **56,354 req/s** | 0.13 ms | 35.5 ms | 14.8 MB | 5.55 MB | 56.8 ms | 2.11x |
| **ZIG** | **118,853 req/s** | 0.05 ms | 16.8 ms | 3.0 MB | 183.6 KB | 1.628 s | 1.00x (fastest) |
| **VELA** | **103,002 req/s** | 0.06 ms | 19.4 ms | 2.0 MB | 102.3 KB | 1.523 s | 1.15x |

### N-Body Simulation (Vector Math & Physics)

*Symplectic orbital simulation of 5 celestial bodies over 5,000,000 steps - pure double-precision vector math*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `156.6 ms` | `155.8 ms ± 1.7 ms` | 0.150s | 1.6 MB | 14.1 KB | 70.5 ms | 1.09x |
| **RUST** | `144.0 ms` | `145.1 ms ± 2.4 ms` | 0.140s | 2.0 MB | 334.5 KB | 1.624 s | 1.00x (fastest) |
| **GO** | `279.1 ms` | `279.0 ms ± 1.2 ms` | 0.270s | 2.1 MB | 1.52 MB | 40.0 ms | 1.94x |
| **ZIG** | `143.6 ms` | `144.2 ms ± 1.9 ms` | 0.140s | 1.9 MB | 9.1 KB | 112.9 ms | 1.00x (fastest) |
| **VELA** | `164.1 ms` | `164.4 ms ± 2.5 ms` | 0.160s | 1.6 MB | 14.1 KB | 121.7 ms | 1.14x |

### Matrix Multiplication (Memory & Cache Locality)

*Dense double matrix multiply N=1000 (1 billion inner ops) - contiguous stride cache locality & loop vectorization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `135.5 ms` | `134.7 ms ± 4.4 ms` | 0.130s | 24.1 MB | 14.1 KB | 57.4 ms | 1.00x (fastest) |
| **RUST** | `147.5 ms` | `150.0 ms ± 7.5 ms` | 0.130s | 24.8 MB | 331.7 KB | 1.634 s | 1.09x |
| **GO** | `457.8 ms` | `456.7 ms ± 4.6 ms` | 0.450s | 25.4 MB | 1.52 MB | 40.8 ms | 3.38x |
| **ZIG** | `238.6 ms` | `242.8 ms ± 11.5 ms` | 0.220s | 24.4 MB | 6.4 KB | 95.7 ms | 1.76x |
| **VELA** | `150.0 ms` | `153.5 ms ± 7.1 ms` | 0.140s | 24.2 MB | 14.2 KB | 133.2 ms | 1.11x |

### Sharded Ledger (SafeBlocks) (Fine-Grained R/W Locking)

*256 sharded rwlock accounts across 4 workers (500k ops: 80% parallel reads, 20% deadlock-free sorted transfers)*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `8.9 ms` | `8.9 ms ± 261.6 µs` | 0.020s | 1.6 MB | 14.1 KB | 57.3 ms | 1.49x |
| **RUST** | `6.1 ms` | `6.1 ms ± 194.1 µs` | 0.010s | 2.3 MB | 360.5 KB | 1.762 s | 1.02x |
| **GO** | `11.0 ms` | `10.8 ms ± 448.7 µs` | 0.010s | 2.2 MB | 1.54 MB | 36.5 ms | 1.86x |
| **ZIG** | `9.1 ms` | `9.0 ms ± 496.0 µs` | 0.020s | 2.8 MB | 184.1 KB | 1.642 s | 1.53x |
| **VELA** | `5.9 ms` | `5.9 ms ± 265.6 µs` | 0.010s | 1.6 MB | 34.3 KB | 411.6 ms | 1.00x (fastest) |

