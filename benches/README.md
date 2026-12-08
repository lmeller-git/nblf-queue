# Benchmarks

## Tests

- `single thread`: `N` items are pushed and popped sequentially from a queue.
- `spsc`: One thread pushes N items. Another thread pops `N` items.
- `mpsc`: `T` threads push `N / T` items each. Another thread pops `N` items.
- `mpmc`: `T` threads push `N / T` items each. `M` other threads pop `N` total items.

`spsc` test is done for multiple `N`.
`mpmc` test is done for multiple queue capacities.
The concrete values of `N`, `T`, `M` and the queue capacities are listed under [Benchmark parameters](#benchmark-parameters).

To run `mpmc` test across multiple capacities, feature `alloc` must be enabled.
To bench `crossbeam_queue::ArrayQueue`, `RUSTFLAGS=--cfg bench_crossbeam` and feature `alloc` must be provided.


## Running

To run all benchmarks:

```bash
RUSTFLAGS="--cfg bench_crossbeam" cargo bench --all-features
```

## Results

### Setup

| | |
|---|---|
| CPU | AMD Ryzen 7 9800X3D, 8 cores / 16 threads (SMT on), 1 socket, max 5.27 GHz |
| Cache | L1d 384 KiB (8x48), L2 8 MiB (8x1), L3 96 MiB (shared, 3D V-Cache) |
| RAM | 60 GiB |
| OS / kernel | Linux 6.18.66-2-cachyos-lts (CachyOS), x86_64 |
| CPU governor | `performance` |
| rustc / cargo | 1.99.1 (2026-10-13), LLVM 23.1.1 / cargo 1.99.1 |
| Crate version | nblf-queue 0.3.0, criterion 0.8 |
| Command | `RUSTFLAGS="--cfg bench_crossbeam" cargo bench --all-features` |
| Criterion | defaults: 100 samples, 3 s warm-up, 5 s target time |


> [!NOTE]
> This is a local work machine, so the benchmarks did not run in an isolated environment.
> It is further expected that performance varies across different targets, as it depends strongly on things like cache size.


### Benchmark parameters

- Items per run (`TOTAL_ITEMS`): **100,000** for mpsc, mpmc, growing tests and single-thread. SPSC uses **N = 1024 / 2048 / 4096 / 8192**.
- Threads: spsc = 1 producer + 1 consumer; mpsc = **2 producers + 1 consumer** (the consumer is the main thread); mpmc = **2 producers + 2 consumers**.
- Queue capacity: single-thread 2; spsc / mpsc / mpmc 64; mpmc capacity sweep 64 / 128 / 256 / 512.
- Growing tests: queue starts at capacity **2** and calls `resize(step)` (step = 32 / 64 / 256 / 512) whenever a push fails. `crossbeam::SegQueue` is unbounded and ignores the step.
- Item type: `i32`/`u32`/`u8`/`&usize`. Single-thread test is 100,000 alternating push/pop pairs, ~9 ns per pair for StaticQueue.
- Producers and consumers busy-spin (`spin_loop`) on full/empty queues.


### Single thread (100,000 push + pop pairs, capacity 2)

| Queue | Time | vs. ArrayQueue |
|---|---|---|
| crossbeam ArrayQueue | 873 µs | 1.00x |
| StaticQueue | 915 µs | 1.05x |
| PooledStaticQueue | 1.87 ms | 2.14x |
| DynamicQueue | 2.52 ms | 2.89x |
| PooledDynamicQueue | 3.54 ms | 4.06x |

### SPSC throughput (Melem/s, median)

| N | Static | Dynamic | PooledStatic | PooledDynamic | crossbeam Array |
|---|---|---|---|---|---|
| 1024 | 38.6 | 20.6 | 16.7 | 11.3 | 19.5 |
| 2048 | 43.7 | 23.2 | 16.6 | 11.8 | 21.4 |
| 4096 | 43.1 | 24.9 | 16.7 | 12.2 | 22.8 |
| 8192 | 40.4 | 25.7 | 17.5 | 12.4 | 23.2 |

### MPSC throughput (Melem/s)

| Queue | Throughput |
|---|---|
| StaticQueue | 22.2 |
| crossbeam ArrayQueue | 22.5 |
| DynamicQueue | 13.3 |
| PooledStaticQueue | 11.7 |
| PooledDynamicQueue | 10.0 |

### MPMC throughput (Melem/s)

| Queue | Throughput |
|---|---|
| crossbeam ArrayQueue | 12.6 |
| StaticQueue | 10.9 |
| DynamicQueue | 10.4 |
| PooledStaticQueue | 9.1 |
| PooledDynamicQueue | 8.0 |

Capacity sweep (64 → 512): flat for every queue (all within ~1–2%), similar performance as mpmc throughput

### Growing queues, growth step 32 → 512

| Test | DynamicQueue | PooledDynamicQueue | crossbeam SegQueue |
|---|---|---|---|
| mpsc | ~13.2 Melem/s | ~9.8 Melem/s | ~27 Melem/s |
| mpmc | 13.2 → 14.5 Melem/s | ~9.7 → 10.2 Melem/s | ~56.7 Melem/s |

Growth step has little effect. Only mpmc DynamicQueue improves slightly with larger steps (~+10%).

