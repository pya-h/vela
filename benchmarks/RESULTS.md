# Vela Benchmark Results

Comparison between **Vela**, **C (GCC -O3)**, **Rust (opt-level=3, LTO)**, **Go (1.26)**, and **Zig (ReleaseFast)** across 10 comprehensive workloads.

* Runs: 7 (Warmup: 2) | Direct timing via `time.perf_counter()`; Peak RSS via GNU `time -v` / `/proc/pid/status` `VmHWM`. All binaries stripped.

### Mandelbrot (CPU & Tight Loops)

*2000x2000 Mandelbrot escape sum (50 max iters) - floating-point & loop optimization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `161.2 ms` | `163.3 ms ± 5.1 ms` | 0.160s | 1.6 MB | 14.1 KB | 39.7 ms | 1.00x (fastest) |
| **RUST** | `179.5 ms` | `177.3 ms ± 4.7 ms` | 0.170s | 2.1 MB | 331.9 KB | 1.735 s | 1.11x |
| **GO** | `179.6 ms` | `180.1 ms ± 2.4 ms` | 0.170s | 2.2 MB | 1.52 MB | 31.3 ms | 1.11x |
| **ZIG** | `172.5 ms` | `173.3 ms ± 3.4 ms` | 0.170s | 1.9 MB | 5.6 KB | 91.8 ms | 1.07x |
| **VELA** | `175.3 ms` | `173.8 ms ± 2.7 ms` | 0.170s | 1.6 MB | 14.1 KB | 87.8 ms | 1.09x |

### Binary Trees (Memory Lifecycles)

*Millions of short-lived nodes (depth 16) - Region bulk free vs GC vs RAII vs Arena*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `229.4 ms` | `233.7 ms ± 10.3 ms` | 0.230s | 9.6 MB | 26.1 KB | 160.3 ms | 2.53x |
| **RUST** | `261.9 ms` | `262.9 ms ± 3.6 ms` | 0.250s | 10.1 MB | 332.0 KB | 1.683 s | 2.89x |
| **GO** | `325.5 ms` | `329.5 ms ± 7.2 ms` | 0.620s | 17.7 MB | 1.52 MB | 30.4 ms | 3.60x |
| **ZIG** | `244.8 ms` | `247.8 ms ± 8.3 ms` | 0.240s | 8.1 MB | 185.2 KB | 1.653 s | 2.70x |
| **VELA** | `90.5 ms` | `90.5 ms ± 2.2 ms` | 0.080s | 7.7 MB | 22.1 KB | 214.2 ms | 1.00x (fastest) |

### Token Ring (Concurrency & Tasks)

*4 concurrent workers passing a token 100,000 times - channel latency & context switching*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `228.4 ms` | `246.8 ms ± 34.6 ms` | 0.200s | 1.6 MB | 14.1 KB | 48.8 ms | 15.35x |
| **RUST** | `255.3 ms` | `250.0 ms ± 19.0 ms` | 0.210s | 2.2 MB | 394.8 KB | 1.857 s | 17.15x |
| **GO** | `14.9 ms` | `14.9 ms ± 796.8 µs` | 0.010s | 2.2 MB | 1.53 MB | 29.3 ms | 1.00x (fastest) |
| **ZIG** | `217.3 ms` | `233.6 ms ± 28.9 ms` | 0.240s | 2.9 MB | 184.6 KB | 1.595 s | 14.60x |
| **VELA** | `30.9 ms` | `31.3 ms ± 1.2 ms` | 0.110s | 1.8 MB | 34.3 KB | 375.0 ms | 2.08x |

### Quicksort (Contiguous Slices)

*In-place quicksort of 2,500,000 64-bit integers - array indexing, swapping & cache lines*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `158.1 ms` | `158.8 ms ± 3.7 ms` | 0.150s | 20.5 MB | 14.1 KB | 73.7 ms | 1.10x |
| **RUST** | `143.8 ms` | `144.2 ms ± 3.6 ms` | 0.130s | 20.9 MB | 332.0 KB | 1.646 s | 1.00x (fastest) |
| **GO** | `172.4 ms` | `172.8 ms ± 1.9 ms` | 0.160s | 21.8 MB | 1.52 MB | 30.4 ms | 1.20x |
| **ZIG** | `143.5 ms` | `143.6 ms ± 3.4 ms` | 0.140s | 21.0 MB | 182.6 KB | 1.635 s | 1.00x (fastest) |
| **VELA** | `168.9 ms` | `169.1 ms ± 2.2 ms` | 0.160s | 20.5 MB | 14.1 KB | 103.0 ms | 1.18x |

### Prime Sieve (Flat Memory Access)

*Sieve of Eratosthenes up to 30,000,000 - flat boolean buffer stride traversal*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `117.1 ms` | `120.9 ms ± 18.1 ms` | 0.100s | 29.8 MB | 14.1 KB | 46.1 ms | 1.11x |
| **RUST** | `105.7 ms` | `103.7 ms ± 12.8 ms` | 0.090s | 30.4 MB | 331.1 KB | 1.655 s | 1.00x (fastest) |
| **GO** | `114.8 ms` | `120.8 ms ± 11.9 ms` | 0.130s | 31.1 MB | 1.52 MB | 30.0 ms | 1.09x |
| **ZIG** | `110.2 ms` | `113.3 ms ± 18.3 ms` | 0.110s | 30.2 MB | 182.5 KB | 1.624 s | 1.04x |
| **VELA** | `117.5 ms` | `118.8 ms ± 6.4 ms` | 0.120s | 30.0 MB | 14.1 KB | 108.5 ms | 1.11x |

### Hash Map (Hashing & Lookups)

*5,000,000 random inserts/lookups over 200,000 keys - collision probing & map resizing*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `75.6 ms` | `74.3 ms ± 6.5 ms` | 0.070s | 19.3 MB | 14.1 KB | 48.0 ms | 1.10x |
| **RUST** | `72.8 ms` | `75.2 ms ± 9.5 ms` | 0.080s | 8.6 MB | 342.8 KB | 1.744 s | 1.06x |
| **GO** | `89.3 ms` | `89.7 ms ± 1.6 ms` | 0.070s | 8.6 MB | 1.52 MB | 29.4 ms | 1.30x |
| **ZIG** | `68.8 ms` | `69.6 ms ± 2.0 ms` | 0.060s | 8.3 MB | 184.2 KB | 1.659 s | 1.00x (fastest) |
| **VELA** | `80.2 ms` | `81.5 ms ± 2.5 ms` | 0.070s | 15.9 MB | 18.1 KB | 148.3 ms | 1.17x |

### HTTP Web Server (Networking & Web I/O)

*Minimal concurrent HTTP/1.1 JSON & health endpoints across 4 worker threads (2,000 reqs/run)*

| Language | Throughput (RPS) | P95 Latency | 2000 Reqs Time | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | **73,316 req/s** | 0.07 ms | 27.3 ms | 1.7 MB | 14.1 KB | 57.7 ms | 1.00x (fastest) |
| **RUST** | **70,534 req/s** | 0.06 ms | 28.4 ms | 2.2 MB | 363.1 KB | 1.827 s | 1.04x |
| **GO** | **44,448 req/s** | 0.15 ms | 45.0 ms | 15.7 MB | 5.55 MB | 77.0 ms | 1.65x |
| **ZIG** | **70,222 req/s** | 0.07 ms | 28.5 ms | 3.0 MB | 183.6 KB | 1.635 s | 1.04x |
| **VELA** | **71,495 req/s** | 0.09 ms | 28.0 ms | 3.3 MB | 238.4 KB | 2.971 s | 1.03x |

### N-Body Simulation (Vector Math & Physics)

*Symplectic orbital simulation of 5 celestial bodies over 5,000,000 steps - pure double-precision vector math*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `156.4 ms` | `155.9 ms ± 3.1 ms` | 0.150s | 1.6 MB | 14.1 KB | 71.5 ms | 1.10x |
| **RUST** | `142.3 ms` | `144.6 ms ± 6.7 ms` | 0.140s | 2.0 MB | 334.5 KB | 1.682 s | 1.00x (fastest) |
| **GO** | `275.7 ms` | `276.1 ms ± 2.8 ms` | 0.280s | 2.2 MB | 1.52 MB | 29.4 ms | 1.94x |
| **ZIG** | `143.3 ms` | `144.7 ms ± 2.9 ms` | 0.140s | 1.9 MB | 9.1 KB | 86.5 ms | 1.01x |
| **VELA** | `163.9 ms` | `164.0 ms ± 2.9 ms` | 0.160s | 1.6 MB | 18.1 KB | 137.5 ms | 1.15x |

### Matrix Multiplication (Memory & Cache Locality)

*Dense double matrix multiply N=1000 (1 billion inner ops) - contiguous stride cache locality & loop vectorization*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `154.1 ms` | `152.7 ms ± 3.6 ms` | 0.140s | 24.1 MB | 14.1 KB | 51.1 ms | 1.00x (fastest) |
| **RUST** | `159.6 ms` | `157.7 ms ± 15.2 ms` | 0.130s | 24.8 MB | 331.7 KB | 1.653 s | 1.04x |
| **GO** | `526.0 ms` | `1.005 s ± 1.288 s` | 0.530s | 25.7 MB | 1.52 MB | 33.5 ms | 3.41x |
| **ZIG** | `270.3 ms` | `284.0 ms ± 48.3 ms` | 0.300s | 24.4 MB | 6.4 KB | 144.1 ms | 1.75x |
| **VELA** | `160.7 ms` | `179.2 ms ± 41.8 ms` | 0.180s | 24.2 MB | 18.1 KB | 262.0 ms | 1.04x |

### Sharded Ledger (SafeBlocks) (Fine-Grained R/W Locking)

*256 sharded rwlock accounts across 4 workers (500k ops: 80% parallel reads, 20% deadlock-free sorted transfers)*

| Language | Median Time | Mean ± Stddev | CPU (User + Sys) | Peak RSS | Binary Size | Compile Time | Rel. to Fastest |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C** | `26.5 ms` | `26.3 ms ± 860.2 µs` | 0.080s | 1.6 MB | 14.1 KB | 110.8 ms | 1.63x |
| **RUST** | `16.3 ms` | `15.3 ms ± 3.0 ms` | 0.020s | 2.1 MB | 360.5 KB | 2.157 s | 1.00x (fastest) |
| **GO** | `27.4 ms` | `27.1 ms ± 3.4 ms` | 0.040s | 2.2 MB | 1.54 MB | 71.3 ms | 1.69x |
| **ZIG** | `24.7 ms` | `24.7 ms ± 738.3 µs` | 0.060s | 2.7 MB | 184.1 KB | 2.101 s | 1.52x |
| **VELA** | `34.4 ms` | `43.8 ms ± 25.4 ms` | 0.020s | 1.8 MB | 30.3 KB | 524.7 ms | 2.12x |

