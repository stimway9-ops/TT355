# Lab 11 — Code Obfuscation Techniques

**Language:** Rust  
**Topics:** Argument-count obfuscation · Packed parameters · Variadic-style encoding · Code scattering · Dynamic dispatch · Closure scatter

---

## Overview

Obfuscation makes reverse engineering harder by hiding the program's true logic from static analysis.
This lab implements two major families of obfuscation techniques, each demonstrated with multiple Rust patterns.

---

## Topic 1 — Argument Count Obfuscation

The goal is to disguise the number, type, or meaning of a function's real parameters.

### 1a. Dummy Parameters
```rust
fn obf_add_dummy(a: i32, b: i32, _noise1: i32, _noise2: i32) -> i32 {
    a + b   // _noise1, _noise2 are never used
}
```
A reverse engineer sees a 4-argument function and must determine which parameters matter.

### 1b. Packed Parameters
Two values are bit-packed into a single integer before the call:
```rust
let packed = (a as i32) << 16 | (b as i32);   // caller
let a = (packed >> 16) as i16;                 // callee unpacks
let b = (packed & 0xFFFF) as i16;
```
Used in: license key validation, protocol parsers.

### 1c. Variadic-style (Slice) Obfuscation
```rust
fn obf_add_variadic(args: &[i32]) -> i32 {
    args[0] + args[1]  // remaining elements are decoys
}
obf_add_variadic(&[5, 3, 999, 888, 777]);
```
Analogous to C's `va_list`; the extra arguments hide the arity.

### 1d. XOR-encoded Parameters
Values are XOR'd with a key before being passed:
```rust
let enc_a = value ^ PARAM_KEY;   // caller encodes
let real  = enc_a ^ PARAM_KEY;   // callee decodes (XOR is self-inverse)
```
The binary never stores the plaintext parameter value in registers at the call site.

---

## Topic 2 — Code Scattering in Memory

The goal is to prevent static analysis from following a contiguous execution path.

### 2a. Function Pointer Dispatch
```rust
let pipeline: &[fn(i32) -> i32] = &[step_increment, step_double, step_square, step_negate];
pipeline.iter().fold(input, |acc, f| f(acc));
```
Each function lives at a different address; the pipeline table acts as a jump table.

### 2b. Dynamic Dispatch via Trait Objects
```rust
let pipe: Vec<Box<dyn Transform>> = build_dynamic_pipeline(seed);
```
The concrete types (`Add`, `Mul`, `Xor`, `RotLeft`) are resolved at runtime through vtables.
A static disassembler cannot determine which `apply()` implementations will run.

### 2c. Closure-based Scatter
```rust
let closures: Vec<Box<dyn Fn(i32) -> i32>> = vec![
    Box::new(move |x| x ^ key),
    Box::new(|x| x.wrapping_add(0x1337)),
    ...
];
```
Each closure is independently heap-allocated; the "code" is physically scattered across the heap.

---

## Build & Run

```bash
cargo build --release
./target/release/lab11
```

### Expected output (excerpt)
```
1b. Packed Parameters
  packed = 0x00050003
  obf_add_packed(packed) = 8

2a. Function Pointer Dispatch
  Pipeline: increment → double → square → negate
  Input  = 5
  Output = -144

2c. Closure-based Code Scatter
  Deterministic? YES ✓
```

---

## Use Cases in the Wild

| Technique | Real-world usage |
|---|---|
| Dummy parameters | License check obfuscation in commercial software |
| Packed parameters | Protocol encoding, DRM key derivation |
| Function pointer tables | Malware polymorphic dispatch, VM-based protectors |
| Trait objects / vtables | C++ virtual call obfuscation |
| Heap-scattered closures | JavaScript obfuscators, packer stubs |

---

## Further Extensions (lab assignment tasks)

- VM-based obfuscator with custom bytecode interpreter
- Control-flow flattening: replace if/else chains with a state-machine dispatch loop
- Polymorphic engine: regenerate equivalent code with different instruction sequences
- Anti-VM + anti-debug combination harness
