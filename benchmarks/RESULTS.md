# Vela Benchmark Results

Comparison between **Vela**, **C (GCC -O3)**, **Rust (opt-level=3, LTO)**, **Go (1.26)**, and **Zig (ReleaseFast)** across 10 comprehensive workloads.

* Runs: 7 (Warmup: 2) | Direct timing via `time.perf_counter()`; Peak RSS via GNU `time -v` / `/proc/pid/status` `VmHWM`. All binaries stripped.

### Mandelbrot (CPU & Tight Loops)

*2000x2000 Mandelbrot escape sum (50 max iters) - floating-point & loop optimization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `158.3 ms` | `159.5 ms ± 2.1 ms` | 0.160s | 1.7 MB | 14.1 KB | 109.8 ms | 1.00x (fastest) |
| **RUST** | `171.6 ms` | `172.0 ms ± 1.1 ms` | 0.170s | 2.0 MB | 331.9 KB | 1.834 s | 1.08x |
| **GO** | `179.3 ms` | `179.3 ms ± 1.7 ms` | 0.170s | 2.1 MB | 1.52 MB | 173.4 ms | 1.13x |
| **ZIG** | `170.5 ms` | `171.8 ms ± 3.7 ms` | 0.170s | 1.9 MB | 5.6 KB | 239.5 ms | 1.08x |
| **VELA** | `171.7 ms` | `172.0 ms ± 2.1 ms` | 0.170s | 1.6 MB | 14.1 KB | 120.0 ms | 1.08x |

### Binary Trees (Memory Lifecycles)

*Millions of short-lived nodes (depth 16) - Region bulk free vs GC vs RAII vs Arena*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `226.7 ms` | `229.2 ms ± 5.5 ms` | 0.220s | 9.6 MB | 26.1 KB | 167.6 ms | 2.58x |
| **RUST** | `255.1 ms` | `255.9 ms ± 3.6 ms` | 0.250s | 10.0 MB | 332.0 KB | 1.603 s | 2.91x |
| **GO** | `323.1 ms` | `319.8 ms ± 10.5 ms` | 0.610s | 16.8 MB | 1.52 MB | 34.6 ms | 3.68x |
| **ZIG** | `243.9 ms` | `243.2 ms ± 4.4 ms` | 0.240s | 7.9 MB | 185.2 KB | 1.588 s | 2.78x |
| **VELA** | `87.8 ms` | `87.9 ms ± 2.7 ms` | 0.080s | 7.7 MB | 22.1 KB | 209.4 ms | 1.00x (fastest) |

### Token Ring (Concurrency & Tasks)

*4 concurrent workers passing a token 100,000 times - channel latency & context switching*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `237.6 ms` | `238.8 ms ± 21.9 ms` | 0.210s | 1.6 MB | 14.1 KB | 54.9 ms | 15.52x |
| **RUST** | `213.0 ms` | `228.0 ms ± 32.3 ms` | 0.250s | 2.2 MB | 394.8 KB | 1.774 s | 13.91x |
| **GO** | `15.3 ms` | `15.2 ms ± 403.4 µs` | 0.010s | 2.2 MB | 1.53 MB | 35.3 ms | 1.00x (fastest) |
| **ZIG** | `227.6 ms` | `229.3 ms ± 33.0 ms` | 0.230s | 2.7 MB | 184.6 KB | 1.557 s | 14.87x |
| **VELA** | `30.9 ms` | `31.3 ms ± 2.4 ms` | 0.110s | 1.8 MB | 34.3 KB | 357.0 ms | 2.02x |

### Quicksort (Contiguous Slices)

*In-place quicksort of 2,500,000 64-bit integers - array indexing, swapping & cache lines*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `156.9 ms` | `157.5 ms ± 2.9 ms` | 0.150s | 20.5 MB | 14.1 KB | 69.0 ms | 1.12x |
| **RUST** | `140.7 ms` | `144.0 ms ± 5.7 ms` | 0.130s | 21.0 MB | 332.0 KB | 1.582 s | 1.00x (fastest) |
| **GO** | `168.8 ms` | `168.6 ms ± 1.7 ms` | 0.170s | 21.4 MB | 1.52 MB | 26.8 ms | 1.20x |
| **ZIG** | `140.1 ms` | `141.4 ms ± 2.4 ms` | 0.130s | 20.8 MB | 182.6 KB | 1.565 s | 1.00x (fastest) |
| **VELA** | `167.5 ms` | `167.6 ms ± 2.1 ms` | 0.150s | 20.5 MB | 14.1 KB | 104.2 ms | 1.20x |

### Prime Sieve (Flat Memory Access)

*Sieve of Eratosthenes up to 30,000,000 - flat boolean buffer stride traversal*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `104.5 ms` | `104.7 ms ± 3.7 ms` | 0.100s | 29.8 MB | 14.1 KB | 36.1 ms | 1.11x |
| **RUST** | `99.1 ms` | `97.0 ms ± 7.5 ms` | 0.100s | 30.5 MB | 331.1 KB | 1.587 s | 1.06x |
| **GO** | `106.4 ms` | `107.0 ms ± 5.1 ms` | 0.090s | 31.1 MB | 1.52 MB | 28.1 ms | 1.13x |
| **ZIG** | `93.8 ms` | `94.7 ms ± 2.7 ms` | 0.090s | 30.3 MB | 182.5 KB | 1.553 s | 1.00x (fastest) |
| **VELA** | `125.6 ms` | `124.3 ms ± 4.4 ms` | 0.110s | 30.0 MB | 14.1 KB | 107.7 ms | 1.34x |

### Hash Map (Hashing & Lookups)

*5,000,000 random inserts/lookups over 200,000 keys - collision probing & map resizing*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `64.1 ms` | `64.6 ms ± 3.1 ms` | 0.060s | 19.3 MB | 14.1 KB | 45.8 ms | 1.00x (fastest) |
| **RUST** | `64.6 ms` | `66.3 ms ± 3.2 ms` | 0.060s | 8.7 MB | 342.8 KB | 1.684 s | 1.01x |
| **GO** | `83.9 ms` | `84.6 ms ± 5.2 ms` | 0.080s | 8.6 MB | 1.52 MB | 29.1 ms | 1.31x |
| **ZIG** | `66.5 ms` | `66.9 ms ± 848.7 µs` | 0.060s | 8.3 MB | 184.2 KB | 1.605 s | 1.04x |
| **VELA** | `78.4 ms` | `78.7 ms ± 2.0 ms` | 0.070s | 15.9 MB | 18.1 KB | 147.7 ms | 1.22x |

### HTTP Web Server (Networking & Web I/O)

*Minimal concurrent HTTP/1.1 JSON & health endpoints across 4 worker threads (2,000 reqs/run)*

| Language | Throughput (RPS) | P95 Latency | 2000 Reqs Time | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | **67,886 req/s** | 0.08 ms | 29.5 ms | 1.7 MB | 14.1 KB | 58.5 ms | 1.06x |
| **RUST** | **71,748 req/s** | 0.07 ms | 27.9 ms | 2.2 MB | 363.1 KB | 1.732 s | 1.00x (fastest) |
| **GO** | **42,936 req/s** | 0.15 ms | 46.6 ms | 14.5 MB | 5.55 MB | 80.3 ms | 1.67x |
| **ZIG** | **71,669 req/s** | 0.07 ms | 27.9 ms | 3.0 MB | 183.6 KB | 1.566 s | 1.00x (fastest) |
| **VELA** | **71,682 req/s** | 0.08 ms | 27.9 ms | 3.3 MB | 238.4 KB | 2.855 s | 1.00x (fastest) |

### N-Body Simulation (Vector Math & Physics)

*Symplectic orbital simulation of 5 celestial bodies over 5,000,000 steps - pure double-precision vector math*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `152.3 ms` | `152.8 ms ± 1.3 ms` | 0.150s | 1.6 MB | 14.1 KB | 59.7 ms | 1.09x |
| **RUST** | `139.1 ms` | `139.8 ms ± 1.4 ms` | 0.140s | 2.0 MB | 334.5 KB | 1.592 s | 1.00x (fastest) |
| **GO** | `275.6 ms` | `275.7 ms ± 701.4 µs` | 0.270s | 2.2 MB | 1.52 MB | 26.7 ms | 1.98x |
| **ZIG** | `140.9 ms` | `140.9 ms ± 244.8 µs` | 0.140s | 1.9 MB | 9.1 KB | 88.2 ms | 1.01x |
| **VELA** | `161.1 ms` | `162.1 ms ± 2.3 ms` | 0.160s | 1.6 MB | 18.1 KB | 126.0 ms | 1.16x |

### Matrix Multiplication (Memory & Cache Locality)

*Dense double matrix multiply N=1000 (1 billion inner ops) - contiguous stride cache locality & loop vectorization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `124.6 ms` | `127.0 ms ± 5.6 ms` | 0.120s | 24.1 MB | 14.1 KB | 46.7 ms | 1.00x (fastest) |
| **RUST** | `136.0 ms` | `138.5 ms ± 7.5 ms` | 0.130s | 24.6 MB | 331.7 KB | 1.602 s | 1.09x |
| **GO** | `450.0 ms` | `450.4 ms ± 2.3 ms` | 0.460s | 25.3 MB | 1.52 MB | 27.0 ms | 3.61x |
| **ZIG** | `235.0 ms` | `243.9 ms ± 14.8 ms` | 0.210s | 24.4 MB | 6.4 KB | 68.3 ms | 1.89x |
| **VELA** | `146.4 ms` | `146.1 ms ± 3.9 ms` | 0.130s | 24.2 MB | 18.1 KB | 162.7 ms | 1.18x |

### Sharded Ledger (SafeBlocks) (Fine-Grained R/W Locking)

*256 sharded rwlock accounts across 4 workers (500k ops: 80% parallel reads, 20% deadlock-free sorted transfers)*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `8.7 ms` | `8.7 ms ± 263.2 µs` | 0.020s | 1.6 MB | 14.1 KB | 48.0 ms | 1.42x |
| **RUST** | `6.1 ms` | `6.1 ms ± 218.3 µs` | 0.010s | 2.2 MB | 360.5 KB | 1.688 s | 1.00x (fastest) |
| **GO** | `10.0 ms` | `9.8 ms ± 765.2 µs` | 0.010s | 2.2 MB | 1.54 MB | 25.2 ms | 1.64x |
| **ZIG** | `9.0 ms` | `8.9 ms ± 274.6 µs` | 0.020s | 2.7 MB | 184.1 KB | 1.563 s | 1.48x |
| **VELA** | `6.1 ms` | `6.1 ms ± 210.7 µs` | 0.010s | 1.8 MB | 34.3 KB | 383.1 ms | 1.00x (fastest) |

