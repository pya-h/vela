# Vela Benchmark Results

Comparison between **Vela**, **C (GCC -O3)**, **Rust (opt-level=3, LTO)**, **Go (1.26)**, and **Zig (ReleaseFast)** across 10 comprehensive workloads.

* Runs: 7 (Warmup: 2) | Direct timing via `time.perf_counter()`; Peak RSS via GNU `time -v` / `/proc/pid/status` `VmHWM`. All binaries stripped.

### Mandelbrot (CPU & Tight Loops)

*2000x2000 Mandelbrot escape sum (50 max iters) - floating-point & loop optimization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `169.5 ms` | `169.1 ms ± 4.7 ms` | 0.160s | 1.6 MB | 14.1 KB | 48.0 ms | 1.00x (fastest) |
| **RUST** | `179.1 ms` | `180.1 ms ± 3.6 ms` | 0.170s | 2.1 MB | 331.9 KB | 1.671 s | 1.06x |
| **GO** | `180.3 ms` | `180.5 ms ± 1.5 ms` | 0.180s | 2.3 MB | 1.52 MB | 40.7 ms | 1.06x |
| **ZIG** | `174.8 ms` | `175.4 ms ± 2.8 ms` | 0.170s | 1.9 MB | 5.6 KB | 90.9 ms | 1.03x |
| **VELA** | `174.7 ms` | `174.7 ms ± 2.2 ms` | 0.170s | 1.7 MB | 14.1 KB | 88.8 ms | 1.03x |

### Binary Trees (Memory Lifecycles)

*Millions of short-lived nodes (depth 16) - Region bulk free vs GC vs RAII vs Arena*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `233.5 ms` | `233.5 ms ± 1.7 ms` | 0.220s | 9.5 MB | 26.1 KB | 175.2 ms | 2.83x |
| **RUST** | `267.3 ms` | `267.9 ms ± 4.5 ms` | 0.250s | 10.0 MB | 332.0 KB | 1.661 s | 3.23x |
| **GO** | `328.7 ms` | `329.6 ms ± 8.6 ms` | 0.640s | 17.4 MB | 1.52 MB | 38.2 ms | 3.98x |
| **ZIG** | `249.4 ms` | `249.8 ms ± 6.3 ms` | 0.230s | 7.9 MB | 185.2 KB | 1.683 s | 3.02x |
| **VELA** | `82.6 ms` | `83.4 ms ± 2.8 ms` | 0.070s | 7.7 MB | 22.2 KB | 184.0 ms | 1.00x (fastest) |

### Token Ring (Concurrency & Tasks)

*4 concurrent workers passing a token 100,000 times - channel latency & context switching*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `244.7 ms` | `242.0 ms ± 9.6 ms` | 0.230s | 1.6 MB | 14.1 KB | 58.5 ms | 15.48x |
| **RUST** | `240.1 ms` | `234.8 ms ± 16.8 ms` | 0.220s | 2.3 MB | 394.8 KB | 1.944 s | 15.19x |
| **GO** | `15.8 ms` | `15.6 ms ± 1.0 ms` | 0.010s | 2.2 MB | 1.53 MB | 42.3 ms | 1.00x (fastest) |
| **ZIG** | `250.1 ms` | `235.8 ms ± 27.5 ms` | 0.220s | 2.7 MB | 184.6 KB | 1.686 s | 15.82x |
| **VELA** | `31.6 ms` | `31.6 ms ± 481.2 µs` | 0.110s | 1.6 MB | 34.3 KB | 402.2 ms | 2.00x |

### Quicksort (Contiguous Slices)

*In-place quicksort of 2,500,000 64-bit integers - array indexing, swapping & cache lines*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `160.6 ms` | `160.3 ms ± 2.6 ms` | 0.150s | 20.7 MB | 14.1 KB | 78.3 ms | 1.14x |
| **RUST** | `144.3 ms` | `144.7 ms ± 3.1 ms` | 0.130s | 20.9 MB | 332.0 KB | 1.634 s | 1.03x |
| **GO** | `169.9 ms` | `170.0 ms ± 1.6 ms` | 0.170s | 21.5 MB | 1.52 MB | 38.7 ms | 1.21x |
| **ZIG** | `140.8 ms` | `142.6 ms ± 3.8 ms` | 0.130s | 20.8 MB | 182.6 KB | 1.573 s | 1.00x (fastest) |
| **VELA** | `166.3 ms` | `167.3 ms ± 3.1 ms` | 0.150s | 20.5 MB | 14.2 KB | 111.3 ms | 1.18x |

### Prime Sieve (Flat Memory Access)

*Sieve of Eratosthenes up to 30,000,000 - flat boolean buffer stride traversal*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `96.1 ms` | `97.0 ms ± 4.0 ms` | 0.090s | 29.8 MB | 14.1 KB | 60.1 ms | 1.06x |
| **RUST** | `96.4 ms` | `96.9 ms ± 4.3 ms` | 0.080s | 30.6 MB | 331.1 KB | 1.606 s | 1.06x |
| **GO** | `104.0 ms` | `105.0 ms ± 4.7 ms` | 0.100s | 31.1 MB | 1.52 MB | 40.8 ms | 1.14x |
| **ZIG** | `90.9 ms` | `93.0 ms ± 3.7 ms` | 0.080s | 30.2 MB | 182.5 KB | 1.604 s | 1.00x (fastest) |
| **VELA** | `120.4 ms` | `121.3 ms ± 4.6 ms` | 0.100s | 30.0 MB | 14.1 KB | 108.7 ms | 1.32x |

### Hash Map (Hashing & Lookups)

*5,000,000 random inserts/lookups over 200,000 keys - collision probing & map resizing*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `67.6 ms` | `68.9 ms ± 5.4 ms` | 0.060s | 19.4 MB | 14.1 KB | 65.1 ms | 1.07x |
| **RUST** | `66.4 ms` | `67.9 ms ± 5.1 ms` | 0.060s | 8.6 MB | 342.8 KB | 1.690 s | 1.05x |
| **GO** | `84.5 ms` | `84.7 ms ± 1.5 ms` | 0.070s | 8.8 MB | 1.52 MB | 37.8 ms | 1.34x |
| **ZIG** | `72.0 ms` | `70.7 ms ± 3.2 ms` | 0.060s | 8.1 MB | 184.2 KB | 1.661 s | 1.14x |
| **VELA** | `63.2 ms` | `63.6 ms ± 2.6 ms` | 0.050s | 5.9 MB | 18.2 KB | 213.4 ms | 1.00x (fastest) |

### HTTP Web Server (Networking & Web I/O)

*Minimal concurrent HTTP/1.1 JSON & health endpoints across 4 worker threads (2,000 reqs/run)*

| Language | Throughput (RPS) | P95 Latency | 2000 Reqs Time | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | **113,332 req/s** | 0.05 ms | 17.6 ms | 1.7 MB | 14.1 KB | 63.4 ms | 1.00x (fastest) |
| **RUST** | **112,644 req/s** | 0.05 ms | 17.8 ms | 2.3 MB | 363.1 KB | 1.751 s | 1.01x |
| **GO** | **51,676 req/s** | 0.13 ms | 38.7 ms | 14.7 MB | 5.55 MB | 54.8 ms | 2.19x |
| **ZIG** | **106,780 req/s** | 0.05 ms | 18.7 ms | 3.0 MB | 183.6 KB | 1.591 s | 1.06x |
| **VELA** | **99,906 req/s** | 0.07 ms | 20.0 ms | 2.0 MB | 98.3 KB | 1.356 s | 1.13x |

### N-Body Simulation (Vector Math & Physics)

*Symplectic orbital simulation of 5 celestial bodies over 5,000,000 steps - pure double-precision vector math*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `156.5 ms` | `157.4 ms ± 3.2 ms` | 0.150s | 1.6 MB | 14.1 KB | 67.5 ms | 1.09x |
| **RUST** | `143.2 ms` | `144.8 ms ± 4.5 ms` | 0.140s | 2.0 MB | 334.5 KB | 1.632 s | 1.00x (fastest) |
| **GO** | `278.0 ms` | `278.7 ms ± 2.9 ms` | 0.270s | 2.1 MB | 1.52 MB | 40.6 ms | 1.94x |
| **ZIG** | `148.6 ms` | `147.5 ms ± 4.3 ms` | 0.140s | 1.9 MB | 9.1 KB | 112.9 ms | 1.04x |
| **VELA** | `162.7 ms` | `165.3 ms ± 5.4 ms` | 0.160s | 1.6 MB | 14.1 KB | 112.7 ms | 1.14x |

### Matrix Multiplication (Memory & Cache Locality)

*Dense double matrix multiply N=1000 (1 billion inner ops) - contiguous stride cache locality & loop vectorization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `131.0 ms` | `132.3 ms ± 5.7 ms` | 0.130s | 24.1 MB | 14.1 KB | 58.6 ms | 1.00x (fastest) |
| **RUST** | `150.9 ms` | `149.7 ms ± 7.6 ms` | 0.130s | 24.8 MB | 331.7 KB | 1.627 s | 1.15x |
| **GO** | `457.1 ms` | `456.8 ms ± 2.5 ms` | 0.450s | 25.4 MB | 1.52 MB | 40.7 ms | 3.49x |
| **ZIG** | `242.8 ms` | `245.1 ms ± 14.2 ms` | 0.220s | 24.4 MB | 6.4 KB | 98.3 ms | 1.85x |
| **VELA** | `150.4 ms` | `154.4 ms ± 10.1 ms` | 0.150s | 24.1 MB | 14.2 KB | 132.2 ms | 1.15x |

### Sharded Ledger (SafeBlocks) (Fine-Grained R/W Locking)

*256 sharded rwlock accounts across 4 workers (500k ops: 80% parallel reads, 20% deadlock-free sorted transfers)*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `8.9 ms` | `8.9 ms ± 113.3 µs` | 0.020s | 1.6 MB | 14.1 KB | 58.5 ms | 1.54x |
| **RUST** | `6.0 ms` | `6.0 ms ± 141.6 µs` | 0.010s | 2.3 MB | 360.5 KB | 1.829 s | 1.03x |
| **GO** | `10.6 ms` | `10.5 ms ± 627.8 µs` | 0.010s | 2.2 MB | 1.54 MB | 36.1 ms | 1.83x |
| **ZIG** | `9.4 ms` | `9.5 ms ± 601.0 µs` | 0.020s | 2.7 MB | 184.1 KB | 1.696 s | 1.63x |
| **VELA** | `5.8 ms` | `5.9 ms ± 270.8 µs` | 0.010s | 1.8 MB | 34.3 KB | 421.6 ms | 1.00x (fastest) |

