# Vela Benchmark Results

Comparison between **Vela**, **C (GCC -O3)**, **Rust (opt-level=3, LTO)**, **Go (1.26)**, and **Zig (ReleaseFast)** across 10 comprehensive workloads.

* Runs: 7 (Warmup: 2) | Direct timing via `time.perf_counter()`; Peak RSS via GNU `time -v` / `/proc/pid/status` `VmHWM`. All binaries stripped.

### Mandelbrot (CPU & Tight Loops)

*2000x2000 Mandelbrot escape sum (50 max iters) - floating-point & loop optimization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `162.7 ms` | `162.8 ms ± 3.2 ms` | 0.160s | 1.7 MB | 14.1 KB | 40.2 ms | 1.00x (fastest) |
| **RUST** | `183.7 ms` | `184.3 ms ± 7.3 ms` | 0.170s | 2.1 MB | 331.9 KB | 1.789 s | 1.13x |
| **GO** | `182.3 ms` | `183.5 ms ± 4.8 ms` | 0.170s | 2.2 MB | 1.52 MB | 43.4 ms | 1.12x |
| **ZIG** | `173.9 ms` | `174.5 ms ± 1.8 ms` | 0.170s | 1.9 MB | 5.6 KB | 93.2 ms | 1.07x |
| **VELA** | `176.4 ms` | `176.3 ms ± 3.3 ms` | 0.170s | 1.7 MB | 14.1 KB | 84.0 ms | 1.08x |

### Binary Trees (Memory Lifecycles)

*Millions of short-lived nodes (depth 16) - Region bulk free vs GC vs RAII vs Arena*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `233.7 ms` | `233.9 ms ± 2.6 ms` | 0.220s | 9.6 MB | 26.1 KB | 167.4 ms | 2.86x |
| **RUST** | `260.6 ms` | `260.8 ms ± 2.1 ms` | 0.260s | 10.1 MB | 332.0 KB | 1.700 s | 3.18x |
| **GO** | `325.8 ms` | `323.1 ms ± 7.0 ms` | 0.610s | 18.0 MB | 1.52 MB | 43.0 ms | 3.98x |
| **ZIG** | `245.8 ms` | `245.0 ms ± 1.9 ms` | 0.230s | 7.9 MB | 185.2 KB | 1.623 s | 3.00x |
| **VELA** | `81.9 ms` | `82.4 ms ± 2.5 ms` | 0.070s | 7.7 MB | 22.2 KB | 186.4 ms | 1.00x (fastest) |

### Token Ring (Concurrency & Tasks)

*4 concurrent workers passing a token 100,000 times - channel latency & context switching*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `252.2 ms` | `245.9 ms ± 28.9 ms` | 0.210s | 1.6 MB | 14.1 KB | 59.3 ms | 17.00x |
| **RUST** | `218.8 ms` | `223.2 ms ± 19.0 ms` | 0.240s | 2.3 MB | 394.8 KB | 1.785 s | 14.74x |
| **GO** | `14.8 ms` | `15.1 ms ± 888.9 µs` | 0.010s | 2.2 MB | 1.53 MB | 41.4 ms | 1.00x (fastest) |
| **ZIG** | `223.1 ms` | `241.9 ms ± 37.1 ms` | 0.210s | 2.8 MB | 184.6 KB | 1.602 s | 15.03x |
| **VELA** | `31.1 ms` | `31.2 ms ± 1.9 ms` | 0.100s | 1.6 MB | 34.3 KB | 356.9 ms | 2.10x |

### Quicksort (Contiguous Slices)

*In-place quicksort of 2,500,000 64-bit integers - array indexing, swapping & cache lines*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `158.9 ms` | `158.8 ms ± 894.4 µs` | 0.150s | 20.5 MB | 14.1 KB | 77.2 ms | 1.11x |
| **RUST** | `143.3 ms` | `142.7 ms ± 1.9 ms` | 0.130s | 20.9 MB | 332.0 KB | 1.611 s | 1.00x (fastest) |
| **GO** | `172.5 ms` | `172.2 ms ± 2.8 ms` | 0.160s | 21.3 MB | 1.52 MB | 37.4 ms | 1.20x |
| **ZIG** | `143.6 ms` | `144.3 ms ± 2.9 ms` | 0.130s | 20.8 MB | 182.6 KB | 1.601 s | 1.00x (fastest) |
| **VELA** | `165.2 ms` | `166.7 ms ± 3.0 ms` | 0.150s | 20.5 MB | 14.2 KB | 106.7 ms | 1.15x |

### Prime Sieve (Flat Memory Access)

*Sieve of Eratosthenes up to 30,000,000 - flat boolean buffer stride traversal*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `100.0 ms` | `100.4 ms ± 2.8 ms` | 0.100s | 29.8 MB | 14.1 KB | 48.1 ms | 1.08x |
| **RUST** | `96.9 ms` | `97.3 ms ± 4.8 ms` | 0.090s | 30.6 MB | 331.1 KB | 1.634 s | 1.05x |
| **GO** | `109.9 ms` | `109.0 ms ± 2.3 ms` | 0.090s | 31.0 MB | 1.52 MB | 42.5 ms | 1.19x |
| **ZIG** | `92.5 ms` | `93.3 ms ± 2.1 ms` | 0.090s | 30.3 MB | 182.5 KB | 1.615 s | 1.00x (fastest) |
| **VELA** | `120.5 ms` | `119.1 ms ± 3.9 ms` | 0.110s | 30.0 MB | 14.1 KB | 99.6 ms | 1.30x |

### Hash Map (Hashing & Lookups)

*5,000,000 random inserts/lookups over 200,000 keys - collision probing & map resizing*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `67.2 ms` | `67.9 ms ± 2.7 ms` | 0.060s | 19.3 MB | 14.1 KB | 66.1 ms | 1.05x |
| **RUST** | `70.0 ms` | `70.3 ms ± 3.3 ms` | 0.060s | 8.6 MB | 342.8 KB | 1.693 s | 1.09x |
| **GO** | `83.1 ms` | `85.5 ms ± 3.7 ms` | 0.080s | 8.7 MB | 1.52 MB | 40.9 ms | 1.30x |
| **ZIG** | `68.5 ms` | `69.3 ms ± 2.1 ms` | 0.060s | 8.1 MB | 184.2 KB | 1.684 s | 1.07x |
| **VELA** | `63.9 ms` | `64.7 ms ± 2.0 ms` | 0.060s | 5.9 MB | 18.2 KB | 211.3 ms | 1.00x (fastest) |

### HTTP Web Server (Networking & Web I/O)

*Minimal concurrent HTTP/1.1 JSON & health endpoints across 4 worker threads (2,000 reqs/run)*

| Language | Throughput (RPS) | P95 Latency | 2000 Reqs Time | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | **103,359 req/s** | 0.05 ms | 19.3 ms | 1.7 MB | 14.1 KB | 76.1 ms | 1.05x |
| **RUST** | **105,170 req/s** | 0.05 ms | 19.0 ms | 2.3 MB | 363.1 KB | 1.775 s | 1.03x |
| **GO** | **52,557 req/s** | 0.13 ms | 38.1 ms | 14.7 MB | 5.55 MB | 54.6 ms | 2.06x |
| **ZIG** | **108,333 req/s** | 0.05 ms | 18.5 ms | 3.0 MB | 183.6 KB | 1.630 s | 1.00x (fastest) |
| **VELA** | **91,190 req/s** | 0.07 ms | 21.9 ms | 2.0 MB | 98.3 KB | 1.387 s | 1.19x |

### N-Body Simulation (Vector Math & Physics)

*Symplectic orbital simulation of 5 celestial bodies over 5,000,000 steps - pure double-precision vector math*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `155.7 ms` | `156.1 ms ± 942.7 µs` | 0.150s | 1.6 MB | 14.1 KB | 70.8 ms | 1.07x |
| **RUST** | `146.8 ms` | `150.7 ms ± 11.0 ms` | 0.140s | 2.0 MB | 334.5 KB | 1.631 s | 1.01x |
| **GO** | `276.2 ms` | `276.4 ms ± 869.4 µs` | 0.270s | 2.1 MB | 1.52 MB | 39.3 ms | 1.90x |
| **ZIG** | `145.3 ms` | `145.9 ms ± 3.4 ms` | 0.140s | 1.9 MB | 9.1 KB | 114.3 ms | 1.00x (fastest) |
| **VELA** | `165.5 ms` | `172.5 ms ± 19.1 ms` | 0.160s | 1.6 MB | 14.1 KB | 115.3 ms | 1.14x |

### Matrix Multiplication (Memory & Cache Locality)

*Dense double matrix multiply N=1000 (1 billion inner ops) - contiguous stride cache locality & loop vectorization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `138.0 ms` | `137.9 ms ± 3.3 ms` | 0.120s | 24.1 MB | 14.1 KB | 63.0 ms | 1.00x (fastest) |
| **RUST** | `147.7 ms` | `148.7 ms ± 3.3 ms` | 0.140s | 24.8 MB | 331.7 KB | 1.695 s | 1.07x |
| **GO** | `457.2 ms` | `457.6 ms ± 2.4 ms` | 0.450s | 25.3 MB | 1.52 MB | 41.6 ms | 3.31x |
| **ZIG** | `237.4 ms` | `236.6 ms ± 3.6 ms` | 0.220s | 24.4 MB | 6.4 KB | 96.9 ms | 1.72x |
| **VELA** | `149.7 ms` | `151.6 ms ± 4.6 ms` | 0.140s | 24.2 MB | 14.2 KB | 129.0 ms | 1.09x |

### Sharded Ledger (SafeBlocks) (Fine-Grained R/W Locking)

*256 sharded rwlock accounts across 4 workers (500k ops: 80% parallel reads, 20% deadlock-free sorted transfers)*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `8.9 ms` | `8.8 ms ± 416.1 µs` | 0.020s | 1.6 MB | 14.1 KB | 69.6 ms | 1.45x |
| **RUST** | `6.2 ms` | `6.2 ms ± 194.6 µs` | 0.010s | 2.3 MB | 360.5 KB | 1.753 s | 1.00x (fastest) |
| **GO** | `10.8 ms` | `10.8 ms ± 488.4 µs` | 0.010s | 2.2 MB | 1.54 MB | 37.5 ms | 1.75x |
| **ZIG** | `9.0 ms` | `9.0 ms ± 197.4 µs` | 0.020s | 2.8 MB | 184.1 KB | 1.606 s | 1.46x |
| **VELA** | `6.2 ms` | `6.2 ms ± 49.4 µs` | 0.010s | 1.6 MB | 34.3 KB | 411.7 ms | 1.00x (fastest) |

