# Vela Benchmark Results

Comparison between **Vela**, **C (GCC -O3)**, **Rust (opt-level=3, LTO)**, **Go (1.26)**, and **Zig (ReleaseFast)** across 10 comprehensive workloads.

* Runs: 7 (Warmup: 2) | Direct timing via `time.perf_counter()`; Peak RSS via GNU `time -v` / `/proc/pid/status` `VmHWM`. All binaries stripped.

### Mandelbrot (CPU & Tight Loops)

*2000x2000 Mandelbrot escape sum (50 max iters) - floating-point & loop optimization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `164.5 ms` | `164.8 ms ± 2.6 ms` | 0.160s | 1.7 MB | 14.1 KB | 46.5 ms | 1.00x (fastest) |
| **RUST** | `175.7 ms` | `175.9 ms ± 1.1 ms` | 0.170s | 2.0 MB | 331.9 KB | 1.899 s | 1.07x |
| **GO** | `182.3 ms` | `182.3 ms ± 3.5 ms` | 0.180s | 2.1 MB | 1.52 MB | 43.4 ms | 1.11x |
| **ZIG** | `175.4 ms` | `176.8 ms ± 4.1 ms` | 0.170s | 1.9 MB | 5.6 KB | 144.6 ms | 1.07x |
| **VELA** | `176.3 ms` | `179.6 ms ± 6.6 ms` | 0.170s | 1.6 MB | 14.1 KB | 131.0 ms | 1.07x |

### Binary Trees (Memory Lifecycles)

*Millions of short-lived nodes (depth 16) - Region bulk free vs GC vs RAII vs Arena*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `233.7 ms` | `234.9 ms ± 3.4 ms` | 0.230s | 9.6 MB | 26.1 KB | 186.2 ms | 2.68x |
| **RUST** | `266.8 ms` | `264.9 ms ± 3.6 ms` | 0.250s | 9.8 MB | 332.0 KB | 1.652 s | 3.05x |
| **GO** | `319.3 ms` | `322.8 ms ± 9.3 ms` | 0.640s | 18.9 MB | 1.52 MB | 38.2 ms | 3.65x |
| **ZIG** | `247.1 ms` | `248.8 ms ± 6.2 ms` | 0.230s | 7.9 MB | 185.2 KB | 1.702 s | 2.83x |
| **VELA** | `87.4 ms` | `86.8 ms ± 2.7 ms` | 0.080s | 7.7 MB | 22.2 KB | 257.5 ms | 1.00x (fastest) |

### Token Ring (Concurrency & Tasks)

*4 concurrent workers passing a token 100,000 times - channel latency & context switching*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `231.4 ms` | `231.3 ms ± 25.9 ms` | 0.250s | 1.6 MB | 14.1 KB | 67.7 ms | 14.42x |
| **RUST** | `226.0 ms` | `233.5 ms ± 26.8 ms` | 0.230s | 2.5 MB | 394.8 KB | 1.774 s | 14.09x |
| **GO** | `16.0 ms` | `16.0 ms ± 731.8 µs` | 0.010s | 2.2 MB | 1.53 MB | 43.0 ms | 1.00x (fastest) |
| **ZIG** | `213.0 ms` | `215.5 ms ± 30.0 ms` | 0.180s | 2.9 MB | 184.6 KB | 1.659 s | 13.28x |
| **VELA** | `31.0 ms` | `30.8 ms ± 594.3 µs` | 0.110s | 1.8 MB | 34.3 KB | 383.1 ms | 1.93x |

### Quicksort (Contiguous Slices)

*In-place quicksort of 2,500,000 64-bit integers - array indexing, swapping & cache lines*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `158.7 ms` | `159.0 ms ± 1.5 ms` | 0.150s | 20.5 MB | 14.1 KB | 81.5 ms | 1.12x |
| **RUST** | `142.0 ms` | `143.7 ms ± 2.9 ms` | 0.130s | 21.0 MB | 332.0 KB | 1.651 s | 1.00x (fastest) |
| **GO** | `170.9 ms` | `171.5 ms ± 3.2 ms` | 0.160s | 21.5 MB | 1.52 MB | 44.4 ms | 1.20x |
| **ZIG** | `144.5 ms` | `143.3 ms ± 3.2 ms` | 0.130s | 20.8 MB | 182.6 KB | 1.641 s | 1.02x |
| **VELA** | `166.6 ms` | `166.6 ms ± 935.4 µs` | 0.160s | 20.5 MB | 14.2 KB | 139.7 ms | 1.17x |

### Prime Sieve (Flat Memory Access)

*Sieve of Eratosthenes up to 30,000,000 - flat boolean buffer stride traversal*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `117.8 ms` | `117.0 ms ± 5.1 ms` | 0.110s | 29.8 MB | 14.1 KB | 48.8 ms | 1.09x |
| **RUST** | `110.3 ms` | `109.6 ms ± 5.6 ms` | 0.100s | 30.6 MB | 331.1 KB | 1.676 s | 1.02x |
| **GO** | `122.3 ms` | `120.9 ms ± 9.5 ms` | 0.100s | 31.0 MB | 1.52 MB | 39.8 ms | 1.14x |
| **ZIG** | `107.7 ms` | `106.7 ms ± 6.9 ms` | 0.100s | 30.2 MB | 182.5 KB | 1.631 s | 1.00x (fastest) |
| **VELA** | `137.4 ms` | `138.7 ms ± 5.2 ms` | 0.120s | 30.0 MB | 14.2 KB | 148.0 ms | 1.28x |

### Hash Map (Hashing & Lookups)

*5,000,000 random inserts/lookups over 200,000 keys - collision probing & map resizing*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `70.7 ms` | `70.0 ms ± 3.2 ms` | 0.060s | 19.3 MB | 14.1 KB | 60.5 ms | 1.07x |
| **RUST** | `76.2 ms` | `75.5 ms ± 2.9 ms` | 0.070s | 8.6 MB | 342.8 KB | 1.763 s | 1.16x |
| **GO** | `89.2 ms` | `89.4 ms ± 3.3 ms` | 0.070s | 8.7 MB | 1.52 MB | 42.6 ms | 1.35x |
| **ZIG** | `66.9 ms` | `67.9 ms ± 1.6 ms` | 0.060s | 8.3 MB | 184.2 KB | 1.716 s | 1.02x |
| **VELA** | `65.9 ms` | `67.8 ms ± 4.9 ms` | 0.060s | 5.9 MB | 26.2 KB | 380.0 ms | 1.00x (fastest) |

### HTTP Web Server (Networking & Web I/O)

*Minimal concurrent HTTP/1.1 JSON & health endpoints across 4 worker threads (2,000 reqs/run)*

| Language | Throughput (RPS) | P95 Latency | 2000 Reqs Time | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | **111,708 req/s** | 0.05 ms | 17.9 ms | 1.7 MB | 14.1 KB | 75.3 ms | 1.00x (fastest) |
| **RUST** | **110,074 req/s** | 0.05 ms | 18.2 ms | 2.3 MB | 363.1 KB | 1.843 s | 1.01x |
| **GO** | **51,322 req/s** | 0.13 ms | 39.0 ms | 14.3 MB | 5.55 MB | 58.9 ms | 2.18x |
| **ZIG** | **105,270 req/s** | 0.05 ms | 19.0 ms | 3.0 MB | 183.6 KB | 1.674 s | 1.06x |
| **VELA** | **89,520 req/s** | 0.07 ms | 22.3 ms | 3.3 MB | 246.4 KB | 3.105 s | 1.25x |

### N-Body Simulation (Vector Math & Physics)

*Symplectic orbital simulation of 5 celestial bodies over 5,000,000 steps - pure double-precision vector math*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `155.8 ms` | `156.3 ms ± 2.1 ms` | 0.150s | 1.6 MB | 14.1 KB | 73.7 ms | 1.10x |
| **RUST** | `142.2 ms` | `144.6 ms ± 4.7 ms` | 0.140s | 2.0 MB | 334.5 KB | 1.672 s | 1.00x (fastest) |
| **GO** | `279.3 ms` | `279.8 ms ± 2.1 ms` | 0.270s | 2.1 MB | 1.52 MB | 43.6 ms | 1.96x |
| **ZIG** | `146.3 ms` | `148.2 ms ± 4.5 ms` | 0.140s | 1.9 MB | 9.1 KB | 126.1 ms | 1.03x |
| **VELA** | `171.8 ms` | `184.2 ms ± 35.2 ms` | 0.160s | 1.6 MB | 18.1 KB | 169.5 ms | 1.21x |

### Matrix Multiplication (Memory & Cache Locality)

*Dense double matrix multiply N=1000 (1 billion inner ops) - contiguous stride cache locality & loop vectorization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `162.6 ms` | `164.3 ms ± 5.5 ms` | 0.200s | 24.1 MB | 14.1 KB | 56.7 ms | 1.00x (fastest) |
| **RUST** | `177.0 ms` | `182.1 ms ± 14.2 ms` | 0.150s | 24.8 MB | 331.7 KB | 1.873 s | 1.09x |
| **GO** | `527.9 ms` | `548.6 ms ± 74.4 ms` | 0.460s | 25.5 MB | 1.52 MB | 39.5 ms | 3.25x |
| **ZIG** | `254.7 ms` | `257.8 ms ± 12.6 ms` | 0.240s | 24.4 MB | 6.4 KB | 97.9 ms | 1.57x |
| **VELA** | `180.8 ms` | `177.2 ms ± 7.0 ms` | 0.160s | 24.1 MB | 18.2 KB | 218.4 ms | 1.11x |

### Sharded Ledger (SafeBlocks) (Fine-Grained R/W Locking)

*256 sharded rwlock accounts across 4 workers (500k ops: 80% parallel reads, 20% deadlock-free sorted transfers)*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `9.3 ms` | `9.4 ms ± 220.9 µs` | 0.020s | 1.6 MB | 14.1 KB | 67.5 ms | 1.51x |
| **RUST** | `6.5 ms` | `6.4 ms ± 228.9 µs` | 0.010s | 2.3 MB | 360.5 KB | 1.838 s | 1.05x |
| **GO** | `10.9 ms` | `10.8 ms ± 338.8 µs` | 0.010s | 2.2 MB | 1.54 MB | 41.7 ms | 1.75x |
| **ZIG** | `9.2 ms` | `9.2 ms ± 207.7 µs` | 0.020s | 2.8 MB | 184.1 KB | 1.695 s | 1.48x |
| **VELA** | `6.2 ms` | `6.3 ms ± 272.2 µs` | 0.010s | 1.8 MB | 34.3 KB | 439.4 ms | 1.00x (fastest) |

