# Vela Benchmark Results

Comparison between **Vela**, **C (GCC -O3)**, **Rust (opt-level=3, LTO)**, **Go (1.26)**, and **Zig (ReleaseFast)** across 10 comprehensive workloads.

* Runs: 7 (Warmup: 2) | Direct timing via `time.perf_counter()`; Peak RSS via GNU `time -v` / `/proc/pid/status` `VmHWM`. All binaries stripped.

### Mandelbrot (CPU & Tight Loops)

*2000x2000 Mandelbrot escape sum (50 max iters) - floating-point & loop optimization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `163.1 ms` | `163.1 ms ± 3.1 ms` | 0.160s | 1.7 MB | 14.1 KB | 45.3 ms | 1.00x (fastest) |
| **RUST** | `174.2 ms` | `174.7 ms ± 2.3 ms` | 0.170s | 2.2 MB | 331.9 KB | 1.740 s | 1.07x |
| **GO** | `182.2 ms` | `181.9 ms ± 2.0 ms` | 0.170s | 2.1 MB | 1.52 MB | 40.9 ms | 1.12x |
| **ZIG** | `173.3 ms` | `174.1 ms ± 3.3 ms` | 0.170s | 1.9 MB | 5.6 KB | 134.7 ms | 1.06x |
| **VELA** | `173.9 ms` | `175.1 ms ± 3.3 ms` | 0.170s | 1.4 MB | 14.1 KB | 100.8 ms | 1.07x |

### Binary Trees (Memory Lifecycles)

*Millions of short-lived nodes (depth 16) - Region bulk free vs GC vs RAII vs Arena*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `233.5 ms` | `234.0 ms ± 3.0 ms` | 0.220s | 9.6 MB | 26.1 KB | 159.9 ms | 2.66x |
| **RUST** | `264.3 ms` | `264.5 ms ± 2.4 ms` | 0.260s | 10.1 MB | 332.0 KB | 1.706 s | 3.01x |
| **GO** | `323.3 ms` | `324.9 ms ± 14.2 ms` | 0.620s | 16.6 MB | 1.52 MB | 47.1 ms | 3.68x |
| **ZIG** | `245.7 ms` | `246.3 ms ± 4.4 ms` | 0.230s | 7.9 MB | 185.2 KB | 1.638 s | 2.80x |
| **VELA** | `87.9 ms` | `86.5 ms ± 3.5 ms` | 0.070s | 7.5 MB | 22.2 KB | 201.5 ms | 1.00x (fastest) |

### Token Ring (Concurrency & Tasks)

*4 concurrent workers passing a token 100,000 times - channel latency & context switching*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `254.0 ms` | `260.7 ms ± 23.5 ms` | 0.260s | 1.6 MB | 14.1 KB | 62.1 ms | 15.02x |
| **RUST** | `263.1 ms` | `255.3 ms ± 32.8 ms` | 0.220s | 2.4 MB | 394.8 KB | 1.819 s | 15.56x |
| **GO** | `16.9 ms` | `16.6 ms ± 971.8 µs` | 0.010s | 2.2 MB | 1.53 MB | 40.7 ms | 1.00x (fastest) |
| **ZIG** | `252.1 ms` | `255.2 ms ± 22.1 ms` | 0.210s | 2.8 MB | 184.6 KB | 1.599 s | 14.91x |
| **VELA** | `27.3 ms` | `27.1 ms ± 1.2 ms` | 0.090s | 1.5 MB | 34.3 KB | 400.3 ms | 1.61x |

### Quicksort (Contiguous Slices)

*In-place quicksort of 2,500,000 64-bit integers - array indexing, swapping & cache lines*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `159.3 ms` | `159.5 ms ± 3.4 ms` | 0.150s | 20.5 MB | 14.1 KB | 91.5 ms | 1.10x |
| **RUST** | `144.9 ms` | `145.8 ms ± 1.6 ms` | 0.130s | 20.9 MB | 332.0 KB | 1.640 s | 1.00x (fastest) |
| **GO** | `172.5 ms` | `172.1 ms ± 2.1 ms` | 0.160s | 21.3 MB | 1.52 MB | 40.4 ms | 1.19x |
| **ZIG** | `145.9 ms` | `145.4 ms ± 5.8 ms` | 0.130s | 21.0 MB | 182.6 KB | 1.602 s | 1.01x |
| **VELA** | `170.3 ms` | `170.2 ms ± 3.7 ms` | 0.160s | 20.3 MB | 14.2 KB | 138.6 ms | 1.18x |

### Prime Sieve (Flat Memory Access)

*Sieve of Eratosthenes up to 30,000,000 - flat boolean buffer stride traversal*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `102.5 ms` | `103.0 ms ± 5.2 ms` | 0.090s | 29.9 MB | 14.1 KB | 50.9 ms | 1.00x (fastest) |
| **RUST** | `104.6 ms` | `103.4 ms ± 3.1 ms` | 0.100s | 30.3 MB | 331.1 KB | 1.627 s | 1.02x |
| **GO** | `112.0 ms` | `112.5 ms ± 3.3 ms` | 0.110s | 31.1 MB | 1.52 MB | 41.5 ms | 1.09x |
| **ZIG** | `105.9 ms` | `108.5 ms ± 6.6 ms` | 0.100s | 30.2 MB | 182.5 KB | 1.609 s | 1.03x |
| **VELA** | `127.9 ms` | `126.9 ms ± 4.8 ms` | 0.120s | 30.0 MB | 14.1 KB | 109.1 ms | 1.25x |

### Hash Map (Hashing & Lookups)

*5,000,000 random inserts/lookups over 200,000 keys - collision probing & map resizing*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `68.2 ms` | `68.3 ms ± 2.7 ms` | 0.050s | 19.3 MB | 14.1 KB | 57.6 ms | 1.09x |
| **RUST** | `70.7 ms` | `70.5 ms ± 3.1 ms` | 0.060s | 8.6 MB | 342.8 KB | 1.709 s | 1.13x |
| **GO** | `87.0 ms` | `86.4 ms ± 1.6 ms` | 0.070s | 8.5 MB | 1.52 MB | 41.2 ms | 1.39x |
| **ZIG** | `67.6 ms` | `69.0 ms ± 4.1 ms` | 0.060s | 8.1 MB | 184.2 KB | 1.673 s | 1.08x |
| **VELA** | `62.6 ms` | `63.4 ms ± 3.4 ms` | 0.060s | 5.8 MB | 18.2 KB | 185.1 ms | 1.00x (fastest) |

### HTTP Web Server (Networking & Web I/O)

*Minimal concurrent HTTP/1.1 JSON & health endpoints across 4 worker threads (2,000 reqs/run)*

| Language | Throughput (RPS) | P95 Latency | 2000 Reqs Time | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | **111,440 req/s** | 0.05 ms | 17.9 ms | 1.7 MB | 14.1 KB | 63.0 ms | 1.04x |
| **RUST** | **108,250 req/s** | 0.05 ms | 18.5 ms | 2.3 MB | 363.1 KB | 1.760 s | 1.07x |
| **GO** | **53,208 req/s** | 0.13 ms | 37.6 ms | 14.1 MB | 5.55 MB | 59.2 ms | 2.17x |
| **ZIG** | **115,351 req/s** | 0.05 ms | 17.3 ms | 3.0 MB | 183.6 KB | 1.628 s | 1.00x (fastest) |
| **VELA** | **101,528 req/s** | 0.06 ms | 19.7 ms | 2.0 MB | 98.3 KB | 1.570 s | 1.14x |

### N-Body Simulation (Vector Math & Physics)

*Symplectic orbital simulation of 5 celestial bodies over 5,000,000 steps - pure double-precision vector math*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `155.5 ms` | `156.7 ms ± 3.7 ms` | 0.150s | 1.6 MB | 14.1 KB | 68.4 ms | 1.08x |
| **RUST** | `146.5 ms` | `145.5 ms ± 1.8 ms` | 0.140s | 2.0 MB | 334.5 KB | 1.638 s | 1.02x |
| **GO** | `279.2 ms` | `279.4 ms ± 1.5 ms` | 0.270s | 2.2 MB | 1.52 MB | 38.9 ms | 1.94x |
| **ZIG** | `144.1 ms` | `154.0 ms ± 23.4 ms` | 0.140s | 1.9 MB | 9.1 KB | 120.1 ms | 1.00x (fastest) |
| **VELA** | `164.3 ms` | `172.0 ms ± 20.0 ms` | 0.160s | 1.4 MB | 18.1 KB | 134.0 ms | 1.14x |

### Matrix Multiplication (Memory & Cache Locality)

*Dense double matrix multiply N=1000 (1 billion inner ops) - contiguous stride cache locality & loop vectorization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `146.3 ms` | `143.6 ms ± 5.5 ms` | 0.130s | 24.1 MB | 14.1 KB | 64.2 ms | 1.00x (fastest) |
| **RUST** | `150.6 ms` | `146.9 ms ± 12.1 ms` | 0.130s | 24.8 MB | 331.7 KB | 1.636 s | 1.03x |
| **GO** | `454.3 ms` | `453.7 ms ± 2.6 ms` | 0.450s | 25.3 MB | 1.52 MB | 40.2 ms | 3.11x |
| **ZIG** | `249.9 ms` | `249.6 ms ± 14.1 ms` | 0.230s | 24.4 MB | 6.4 KB | 94.9 ms | 1.71x |
| **VELA** | `151.7 ms` | `153.3 ms ± 7.1 ms` | 0.150s | 24.2 MB | 14.2 KB | 149.4 ms | 1.04x |

### Sharded Ledger (SafeBlocks) (Fine-Grained R/W Locking)

*256 sharded rwlock accounts across 4 workers (500k ops: 80% parallel reads, 20% deadlock-free sorted transfers)*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `9.0 ms` | `9.0 ms ± 354.1 µs` | 0.020s | 1.6 MB | 14.1 KB | 61.7 ms | 1.47x |
| **RUST** | `6.2 ms` | `6.1 ms ± 155.4 µs` | 0.010s | 2.3 MB | 360.5 KB | 1.742 s | 1.00x (fastest) |
| **GO** | `10.7 ms` | `10.7 ms ± 343.1 µs` | 0.010s | 2.2 MB | 1.54 MB | 40.1 ms | 1.74x |
| **ZIG** | `9.6 ms` | `9.5 ms ± 360.0 µs` | 0.020s | 2.9 MB | 184.1 KB | 1.601 s | 1.57x |
| **VELA** | `6.1 ms` | `6.1 ms ± 152.5 µs` | 0.010s | 1.8 MB | 34.3 KB | 431.3 ms | 1.00x (fastest) |

