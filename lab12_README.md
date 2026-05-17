# Lab 12 — Executable Packer, CrackMe & Anti-Debug

**Language:** Rust  
**Topics:** XOR packer · Stub unpacker · CrackMe construction & solving · Anti-debugging techniques

---

## Overview

This lab covers three interconnected reverse-engineering and software-protection concepts:
a simple XOR executable packer, a crackme challenge, and anti-debugging primitives —
all implemented in safe Rust with cross-platform guards.

---

## Part 1 — Simple XOR Executable Packer

### Concept
A **packer** protects a binary by:
1. Reading the original executable.
2. Compressing / encrypting it (here: XOR with key `0xAA`).
3. Producing a new binary (`packed.bin`) that contains the encrypted payload.
4. At runtime, a **stub** decrypts the payload and executes it.

```
[program.exe] ──packer──▶ [packed.bin]
[packed.bin]  ──stub───▶  decrypt ──▶ [unpacked.exe] ──▶ run
```

### Implementation

```rust
const XOR_KEY: u8 = 0xAA;

fn xor_transform(data: &mut [u8], key: u8) {
    for byte in data.iter_mut() { *byte ^= key; }
}
```

XOR is symmetric: the same function encrypts and decrypts.

### CLI Usage

```bash
# Pack a binary
./lab12 pack program.exe packed.bin

# Unpack and run
./lab12 unpack packed.bin program_restored.exe
```

### Real Packers vs. This Demo

| Feature | This demo | UPX / Themida |
|---|---|---|
| Encryption | XOR (trivial) | AES / custom ciphers |
| Compression | None | LZ77 / LZMA |
| PE/ELF manipulation | None | Full header rewriting |
| Anti-analysis | Timing check | VM, anti-dump, anti-patch |

---

## Part 2 — CrackMe

### Structure
The password check uses XOR encoding so the plaintext password never appears in the binary:

```rust
const ENCODED_KEY: [u8; 5] = [72, 29, 7, 0, 91];
const CHECK_MASK:  u8 = 0x55;

fn crackme_check(input: &str) -> bool {
    input.bytes().zip(ENCODED_KEY)
         .all(|(ch, k)| (ch ^ CHECK_MASK) == k)
}
```

### Solving (Reverse Engineering)

The check is: `input[i] ^ 0x55 == key[i]`  
Therefore:   `input[i] = key[i] ^ 0x55`

```rust
fn recover_password() -> String {
    ENCODED_KEY.iter().map(|&k| (k ^ CHECK_MASK) as char).collect()
}
```

### Extended Ideas

| Technique | Description |
|---|---|
| Anti-debugging | Exit or corrupt state if debugger is detected |
| Timing attack detection | Abort if loop takes > threshold (debugger slows execution) |
| Self-modifying code | Key changes on each run; correct answer is a moving target |
| Multi-stage checks | Several independent validations that all must pass |

---

## Part 3 — Anti-Debug Primitives

### 3a. Timing Check
A debugger introduces overhead when single-stepping. A tight loop that should complete in
microseconds taking >10ms indicates a debugger:

```rust
let start = Instant::now();
for i in 0..10_000 { _sum = _sum.wrapping_add(i); }
if start.elapsed() > Duration::from_millis(10) { /* debugger! */ }
```

### 3b. Linux `TracerPid` Check
```rust
// /proc/self/status contains:
//   TracerPid: 0        ← no debugger
//   TracerPid: 1234     ← ptrace() attached (e.g. gdb, strace)
```

### 3c. Windows `IsDebuggerPresent`
```rust
#[cfg(target_os = "windows")]
extern "system" { fn IsDebuggerPresent() -> i32; }
```
Gated with `#[cfg]` so the binary compiles and runs on all platforms.

---

## Build & Run

```bash
cargo build --release
./target/release/lab12
```

### Expected output
```
=== XOR Packer Demo (in-memory) ===
  Original   (44 B): "MAGIC_PAYLOAD: Hello from the packed binary!"
  Packed XOR (44 B): [E7, EB, ED, ...]
  Unpacked   (44 B): "MAGIC_PAYLOAD: Hello from the packed binary!"
  Round-trip verification: PASS ✓

=== CrackMe Demo ===
  Recovered (RE): "<password>"
  check("<password>") = PASS ✓

=== Anti-Debug Checks ===
  Timing check : Clean ✓
  TracerPid    : Clean ✓
  All checks passed — no active debugger detected.
```

---

## References

- UPX — open-source packer: https://upx.github.io
- Ghidra — NSA open-source RE tool
- *The Art of Unpacking* — Mark Vincent Yason
- *Practical Malware Analysis* — Sikorski & Honig (Chapter 16–18)
