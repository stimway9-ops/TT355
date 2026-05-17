# Lab 9 — Binary File Structure & Reverse Engineering

**Language:** Rust  
**Topics:** PE/ELF binary formats · Binary sections · Naive disassembler · XOR obfuscation · CrackMe analysis

---

## Overview

This lab explores how compiled programs are stored on disk and how reverse engineers analyse them.
The Rust implementation covers five concrete demos that run entirely without external tools.

---

## Topics Covered

### 1. ELF Header Parsing (Linux)
On Linux the program reads `/proc/self/exe` and parses the first 64 bytes of the ELF header:

| Field | Location | Description |
|---|---|---|
| Magic | bytes 0–3 | `\x7fELF` |
| Class | byte 4 | 32-bit or 64-bit |
| Endianness | byte 5 | 1 = LE, 2 = BE |
| Type | bytes 16–17 | `ET_EXEC`, `ET_DYN`, … |
| Machine | bytes 18–19 | `0x3e` = x86-64, `0xb7` = AArch64 |
| Entry Point | bytes 24–31 | Virtual address of `_start` |

### 2. PE Structure (Windows)
Describes the Portable Executable layout used by `.exe` / `.dll` files:

```
DOS Header (MZ) → PE Signature → COFF Header → Optional Header → Section Table
  .text   .rdata   .data   .bss   .idata   .edata   .rsrc   .reloc
```

### 3. Hello World — Sections Breakdown
Simulates the section map of a compiled `Hello, World!` program:

| Section | Purpose |
|---|---|
| `.text` | Machine code (main, call to puts/cout) |
| `.rodata` | `"Hello, World!\0"` string literal |
| `.data` | Initialised globals |
| `.bss` | Zero-initialised globals |
| `.plt` | Dynamic linker stubs |
| `.symtab` | Debug symbol table |

### 4. Naïve x86-64 Disassembler
A single-byte opcode lookup table maps hex values to x86-64 mnemonics:
`0x55 → push rbp`, `0xC3 → ret`, `0xE8 → call rel32`, etc.
This illustrates how disassemblers build their decode tables.

### 5. XOR Obfuscation / Deobfuscation
XOR is self-inverse: `encrypt(plaintext, key) = decrypt(ciphertext, key)`.  
Used in packers, stealers, and crackmes to hide strings and code.

### 6. CrackMe Password Recovery
Given encoded key array `[72, 29, 7, 0, 91]` and check `input[i] ^ 0x55 == key[i]`,
the password is recovered as `input[i] = key[i] ^ 0x55`.

---

## Build & Run

```bash
cargo build --release
./target/release/lab9
```

### Expected output (Linux)

```
Part 1: ELF Header Parsing
  Bits        : 64
  Endian      : Little-Endian
  Type        : ET_DYN (shared object)
  Machine ISA : x86-64
  Entry point : 0x0000000000009A50
...
Part 6: CrackMe Password Recovery
  Encoded key array  : [72, 29, 7, 0, 91]
  Recovered password : <5-char password>
```

---

## Key Concepts

- **ELF / PE** are container formats that tell the OS loader where to place code and data in memory.
- **Sections** separate code (`.text`) from read-only data (`.rodata`) and mutable data (`.data`).
- **Reverse engineering** starts with disassembly (bytes → mnemonics) and proceeds to decompilation.
- **XOR** is the simplest symmetric cipher; single-byte XOR is trivially broken by frequency analysis.
- **CrackMe** challenges encode the expected password; recovering it is a basic RE exercise.

---

## References

- *ELF-64 Object File Format* — SCO System V ABI
- *PE Format* — Microsoft Documentation
- Ghidra, IDA Pro, objdump — industry disassembly/decompilation tools
