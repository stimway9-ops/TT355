# Lab 13 — System Testing, Stability & Parallel Computing

**Language:** Rust (code examples)  
**Topics:** Software quality properties · Stability & reliability methods · Amdahl's Law · Flynn's taxonomy · Parallel computing models

---

## Overview

Before software is delivered to a client it must pass thorough testing to verify correctness,
stability, and performance. This lab covers the theory and Rust-idiomatic implementations of
the key concepts introduced in the lecture.

---

## 1. Software Quality Properties

| Property | Definition |
|---|---|
| **Stability / Reliability** | Ability to operate without failure for a defined period under defined conditions |
| **Efficiency / Performance** | Effective use of CPU, memory, and I/O resources |
| **Functionality** | Conformance to the original specification and user requirements |
| **Usability** | Ease of use; user-friendly interaction |
| **Security** | Resistance to cyber threats and unauthorised access |
| **Portability** | Ability to run on multiple platforms without modification |

### Stability Components

- **Reliability** — avoidance of crashes and erroneous external intervention
- **Fault detection ease** — how quickly errors can be found and fixed
- **Data integrity** — data survives failures intact
- **Durability** — long operational lifetime
- **Extensibility** — clean addition of new features without regressions

---

## 2. Reliability & Stability Assurance Methods

### Reliability Assurance Programme (RAP)
A formal document specifying organisational and technical measures across the entire lifecycle.

### Design-time Methods
- Compliance with reliability standards from the design phase onward
- Load analysis: determine maximum safe operating thresholds
- Testing: load tests, functional tests, acceptance tests → identify vulnerabilities

### Performance Improvement Methods
- **Architecture design** — horizontally scalable systems capable of handling high load
- **Code optimisation & parallelism** — efficient algorithms and data structures
- **Monitoring** — real-time tracking of key metrics with automated alerts
- **Portability** — multi-platform support from day one

---

## 3. Distributed Systems

> A distributed system is a collection of independent computers that appears to its users as a single coherent system.

### Parallel Computing

Computation that uses multiple processors to work on sub-problems simultaneously.

#### Potential Issues in Parallel Execution

| Problem | Description |
|---|---|
| **Data race** | Two threads read/write the same memory without synchronisation |
| **Starvation** | A thread never gets CPU time |
| **Deadlock** | Two or more threads wait on each other indefinitely |
| **Communication overhead** | Synchronisation messages dominate computation time |

---

## 4. Amdahl's Law

Given a fraction **α** of computation that is inherently sequential:

```
Speedup(p) ≤ 1 / (α + (1 - α) / p)
```

As `p → ∞`, the maximum speedup approaches `1/α`.

### Rust Example

```rust
fn amdahl_speedup(alpha: f64, p: u32) -> f64 {
    1.0 / (alpha + (1.0 - alpha) / p as f64)
}

fn main() {
    let alpha = 0.20; // 20% sequential
    for p in [1, 2, 4, 8, 16, 32] {
        println!("p={:>2}  speedup={:.2}x", p, amdahl_speedup(alpha, p));
    }
}
```

**Output:**
```
p= 1  speedup=1.00x
p= 2  speedup=1.67x
p= 4  speedup=2.50x
p= 8  speedup=3.33x
p=16  speedup=4.00x
p=32  speedup=4.44x   ← approaches 5.0x (= 1/0.20) asymptotically
```

---

## 5. Execution Modes

| Mode | Description |
|---|---|
| **Sequential** | Tasks execute one after another in a fixed order |
| **Multitasking (time-sliced)** | One CPU switches between tasks; pseudo-parallel |
| **Parallel** | Multiple CPUs execute tasks simultaneously |

---

## 6. Types of Parallelism

| Type | Description | Example |
|---|---|---|
| **Multi-processor** | Task split into sub-tasks; each processor handles one | Matrix multiplication |
| **Pipeline** | Stages overlap; output of stage N is input to stage N+1 | FPU pipelines, CPU instruction pipeline |
| **Vector** | SIMD: one instruction operates on multiple data elements | FFT, signal processing |

---

## 7. Flynn's Taxonomy

| Class | Instruction Stream | Data Stream | Example |
|---|---|---|---|
| **SISD** | Single | Single | Classic single-core CPU |
| **SIMD** | Single | Multiple | GPU shader cores, SSE/AVX |
| **MISD** | Multiple | Single | Fault-tolerant flight computers |
| **MIMD** | Multiple | Multiple | Multi-core CPUs, clusters |

---

## 8. Parallel Hardware Classes

| Class | Characteristics |
|---|---|
| **Supercomputers** | Thousands of tightly-coupled CPUs; shared or distributed memory |
| **Clusters** | Commodity servers connected via high-speed network (MPI) |
| **Grid systems** | Geographically distributed heterogeneous resources |

---

## 9. Parallel Programming Models

### OpenMP (C/C++/Fortran)
```c
#pragma omp parallel for
for (int i = 0; i < N; i++) {
    result[i] = compute(data[i]);
}
```

### Rust — Rayon (data parallelism)
```rust
use rayon::prelude::*;

fn parallel_sum(data: &[i64]) -> i64 {
    data.par_iter().sum()
}
```

### Rust — std::thread (task parallelism)
```rust
use std::thread;

let handles: Vec<_> = (0..4).map(|id| {
    thread::spawn(move || {
        println!("Thread {} working", id);
        id * id
    })
}).collect();

let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
println!("{:?}", results);
```

---

## 10. Testing Types

| Test Type | Purpose |
|---|---|
| **Unit test** | Verify individual functions/modules |
| **Load test** | Verify behaviour under peak expected load |
| **Stress test** | Find breaking point beyond normal load |
| **Functional test** | Verify requirements are met end-to-end |
| **Acceptance test** | Client confirms system meets their expectations |
| **Regression test** | Ensure new changes don't break existing behaviour |

### Rust Built-in Testing

```rust
#[test]
fn test_amdahl_single_processor() {
    let speedup = amdahl_speedup(0.5, 1);
    assert!((speedup - 1.0).abs() < 1e-9);
}

#[test]
fn test_amdahl_infinite_processors() {
    // With alpha=0.5, max speedup = 2.0
    let speedup = amdahl_speedup(0.5, 1_000_000);
    assert!((speedup - 2.0).abs() < 0.01);
}
```

Run with:
```bash
cargo test
```

---

## Summary

- Software must satisfy quality properties (reliability, performance, security, portability) before delivery.
- Stability is ensured through a RAP, load analysis, and multi-level testing.
- Parallelism is bounded by Amdahl's Law: the sequential fraction sets the ceiling.
- Flynn's taxonomy classifies parallel architectures (SISD → MIMD).
- Rust provides safe, data-race-free parallelism via `std::thread`, channels, and `rayon`.
