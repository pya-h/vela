# Vela Benchmark Results

Comparison between **Vela**, **C (GCC -O3)**, **Rust (opt-level=3, LTO)**, **Go (1.26)**, and **Zig (ReleaseFast)** across 10 comprehensive workloads.

* Runs: 7 (Warmup: 2) | Direct timing via `time.perf_counter()`; Peak RSS via GNU `time -v` / `/proc/pid/status` `VmHWM`. All binaries stripped.

### Mandelbrot (CPU & Tight Loops)

*2000x2000 Mandelbrot escape sum (50 max iters) - floating-point & loop optimization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `163.1 ms` | `164.7 ms ± 3.7 ms` | 0.160s | 1.7 MB | 14.1 KB | 40.8 ms | 1.00x (fastest) |
| **RUST** | `177.8 ms` | `177.9 ms ± 3.1 ms` | 0.170s | 2.1 MB | 331.9 KB | 1.611 s | 1.09x |
| **GO** | `181.2 ms` | `182.1 ms ± 2.4 ms` | 0.180s | 2.3 MB | 1.52 MB | 36.7 ms | 1.11x |
| **ZIG** | `174.7 ms` | `174.3 ms ± 3.1 ms` | 0.170s | 1.9 MB | 5.6 KB | 88.1 ms | 1.07x |
| **VELA** | `173.5 ms` | `173.9 ms ± 2.2 ms` | 0.170s | 1.6 MB | 14.1 KB | 84.2 ms | 1.06x |

### Binary Trees (Memory Lifecycles)

*Millions of short-lived nodes (depth 16) - Region bulk free vs GC vs RAII vs Arena*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `237.1 ms` | `236.0 ms ± 4.8 ms` | 0.230s | 9.6 MB | 26.1 KB | 161.7 ms | 2.87x |
| **RUST** | `261.3 ms` | `261.2 ms ± 1.5 ms` | 0.260s | 10.0 MB | 332.0 KB | 1.690 s | 3.16x |
| **GO** | `327.8 ms` | `325.0 ms ± 7.6 ms` | 0.620s | 18.0 MB | 1.52 MB | 41.5 ms | 3.97x |
| **ZIG** | `247.0 ms` | `246.2 ms ± 2.6 ms` | 0.230s | 8.0 MB | 185.2 KB | 1.615 s | 2.99x |
| **VELA** | `82.6 ms` | `83.4 ms ± 2.5 ms` | 0.070s | 7.7 MB | 22.2 KB | 186.2 ms | 1.00x (fastest) |

### Token Ring (Concurrency & Tasks)

*4 concurrent workers passing a token 100,000 times - channel latency & context switching*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `252.2 ms` | `246.3 ms ± 35.4 ms` | 0.270s | 1.6 MB | 14.1 KB | 61.6 ms | 15.65x |
| **RUST** | `230.1 ms` | `218.8 ms ± 26.2 ms` | 0.210s | 2.4 MB | 394.8 KB | 1.824 s | 14.28x |
| **GO** | `16.1 ms` | `15.9 ms ± 856.7 µs` | 0.010s | 2.2 MB | 1.53 MB | 38.0 ms | 1.00x (fastest) |
| **ZIG** | `235.3 ms` | `249.7 ms ± 25.6 ms` | 0.230s | 2.8 MB | 184.6 KB | 1.605 s | 14.60x |
| **VELA** | `28.5 ms` | `28.6 ms ± 1.0 ms` | 0.100s | 1.6 MB | 34.3 KB | 377.2 ms | 1.77x |

### Quicksort (Contiguous Slices)

*In-place quicksort of 2,500,000 64-bit integers - array indexing, swapping & cache lines*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `162.3 ms` | `162.5 ms ± 3.4 ms` | 0.150s | 20.5 MB | 14.1 KB | 74.3 ms | 1.12x |
| **RUST** | `146.0 ms` | `146.4 ms ± 2.8 ms` | 0.130s | 20.9 MB | 332.0 KB | 1.642 s | 1.01x |
| **GO** | `174.6 ms` | `174.1 ms ± 2.9 ms` | 0.160s | 21.7 MB | 1.52 MB | 37.7 ms | 1.21x |
| **ZIG** | `144.4 ms` | `145.2 ms ± 3.8 ms` | 0.130s | 20.8 MB | 182.6 KB | 1.608 s | 1.00x (fastest) |
| **VELA** | `169.2 ms` | `168.3 ms ± 2.5 ms` | 0.150s | 20.5 MB | 14.2 KB | 118.0 ms | 1.17x |

### Prime Sieve (Flat Memory Access)

*Sieve of Eratosthenes up to 30,000,000 - flat boolean buffer stride traversal*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `103.5 ms` | `104.8 ms ± 4.9 ms` | 0.090s | 29.8 MB | 14.1 KB | 50.0 ms | 1.04x |
| **RUST** | `104.4 ms` | `105.0 ms ± 6.4 ms` | 0.100s | 30.6 MB | 331.1 KB | 1.628 s | 1.05x |
| **GO** | `112.6 ms` | `111.1 ms ± 2.8 ms` | 0.110s | 31.1 MB | 1.52 MB | 37.8 ms | 1.13x |
| **ZIG** | `99.3 ms` | `100.1 ms ± 5.2 ms` | 0.100s | 30.2 MB | 182.5 KB | 1.588 s | 1.00x (fastest) |
| **VELA** | `126.3 ms` | `125.9 ms ± 3.4 ms` | 0.120s | 30.0 MB | 14.1 KB | 104.9 ms | 1.27x |

### Hash Map (Hashing & Lookups)

*5,000,000 random inserts/lookups over 200,000 keys - collision probing & map resizing*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `65.7 ms` | `66.1 ms ± 2.6 ms` | 0.060s | 19.4 MB | 14.1 KB | 69.1 ms | 1.01x |
| **RUST** | `69.6 ms` | `69.1 ms ± 1.8 ms` | 0.060s | 8.6 MB | 342.8 KB | 1.700 s | 1.07x |
| **GO** | `85.3 ms` | `85.6 ms ± 2.1 ms` | 0.070s | 8.7 MB | 1.52 MB | 36.2 ms | 1.31x |
| **ZIG** | `67.1 ms` | `67.5 ms ± 2.9 ms` | 0.060s | 8.1 MB | 184.2 KB | 1.652 s | 1.03x |
| **VELA** | `65.0 ms` | `65.4 ms ± 1.8 ms` | 0.060s | 5.9 MB | 18.2 KB | 166.2 ms | 1.00x (fastest) |

### HTTP Web Server (Networking & Web I/O)

*Minimal concurrent HTTP/1.1 JSON & health endpoints across 4 worker threads (2,000 reqs/run)*

| Language | Throughput (RPS) | P95 Latency | 2000 Reqs Time | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | **114,747 req/s** | 0.05 ms | 17.4 ms | 1.7 MB | 14.1 KB | 63.3 ms | 1.01x |
| **RUST** | **115,995 req/s** | 0.05 ms | 17.2 ms | 2.3 MB | 363.1 KB | 1.783 s | 1.00x (fastest) |
| **GO** | **55,531 req/s** | 0.12 ms | 36.0 ms | 14.7 MB | 5.55 MB | 53.4 ms | 2.09x |
| **ZIG** | **106,153 req/s** | 0.05 ms | 18.8 ms | 3.0 MB | 183.6 KB | 1.617 s | 1.09x |
| **VELA** | **103,890 req/s** | 0.06 ms | 19.3 ms | 2.0 MB | 94.3 KB | 1.534 s | 1.12x |

### N-Body Simulation (Vector Math & Physics)

*Symplectic orbital simulation of 5 celestial bodies over 5,000,000 steps - pure double-precision vector math*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `159.7 ms` | `158.7 ms ± 3.5 ms` | 0.150s | 1.6 MB | 14.1 KB | 67.8 ms | 1.13x |
| **RUST** | `141.0 ms` | `142.0 ms ± 2.3 ms` | 0.140s | 2.0 MB | 334.5 KB | 1.612 s | 1.00x (fastest) |
| **GO** | `280.9 ms` | `280.9 ms ± 4.4 ms` | 0.280s | 2.3 MB | 1.52 MB | 41.4 ms | 1.99x |
| **ZIG** | `143.8 ms` | `145.8 ms ± 4.4 ms` | 0.140s | 1.9 MB | 9.1 KB | 110.3 ms | 1.02x |
| **VELA** | `165.5 ms` | `167.1 ms ± 3.8 ms` | 0.160s | 1.6 MB | 14.1 KB | 115.0 ms | 1.17x |

### Matrix Multiplication (Memory & Cache Locality)

*Dense double matrix multiply N=1000 (1 billion inner ops) - contiguous stride cache locality & loop vectorization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `136.9 ms` | `139.5 ms ± 9.0 ms` | 0.130s | 24.1 MB | 14.1 KB | 54.5 ms | 1.00x (fastest) |
| **RUST** | `146.5 ms` | `148.1 ms ± 7.6 ms` | 0.140s | 24.7 MB | 331.7 KB | 1.622 s | 1.07x |
| **GO** | `452.0 ms` | `453.4 ms ± 2.6 ms` | 0.450s | 25.5 MB | 1.52 MB | 38.1 ms | 3.30x |
| **ZIG** | `237.0 ms` | `243.6 ms ± 12.7 ms` | 0.240s | 24.4 MB | 6.4 KB | 107.3 ms | 1.73x |
| **VELA** | `153.1 ms` | `152.2 ms ± 3.8 ms` | 0.140s | 24.2 MB | 14.2 KB | 128.3 ms | 1.12x |

### Sharded Ledger (SafeBlocks) (Fine-Grained R/W Locking)

*256 sharded rwlock accounts across 4 workers (500k ops: 80% parallel reads, 20% deadlock-free sorted transfers)*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `9.0 ms` | `9.0 ms ± 301.2 µs` | 0.020s | 1.6 MB | 14.1 KB | 58.8 ms | 1.50x |
| **RUST** | `6.0 ms` | `6.1 ms ± 171.3 µs` | 0.010s | 2.4 MB | 360.5 KB | 1.711 s | 1.00x (fastest) |
| **GO** | `10.9 ms` | `10.9 ms ± 315.9 µs` | 0.010s | 2.2 MB | 1.54 MB | 35.3 ms | 1.80x |
| **ZIG** | `8.9 ms` | `9.0 ms ± 186.9 µs` | 0.020s | 2.8 MB | 184.1 KB | 1.604 s | 1.48x |
| **VELA** | `6.1 ms` | `6.0 ms ± 110.7 µs` | 0.010s | 1.6 MB | 34.3 KB | 408.6 ms | 1.01x |

