# Lab 10 — Software Protection Systems

**Type:** Theoretical / Report  
**Topics:** Classification of SPS · Packers/Encryptors · Copy-protection · Password-based UAS · Hardware keys · Effectiveness metrics

---

## Overview

Software Protection Systems (SPS) defend against:
- Unauthorised copying and distribution (piracy)
- Reverse engineering of proprietary algorithms
- Unauthorised modification (tamper attacks)
- Industrial espionage

---

## 1. Classification of SPS

### By Installation Method

| Type | Description | Strength |
|---|---|---|
| **Post-compile** | Applied to the finished binary | Moderate — clear envelope boundary |
| **Source-integrated** | API calls woven into source code | High — no clear envelope |
| **Combined** | Both techniques applied | Highest |

### By Protection Mechanism

| Type | Description |
|---|---|
| Complex logic | Anti-disassembly, anti-debug, junk code, opaque predicates |
| Encryption | Code/data encrypted; decrypted at runtime |
| Combined | Layered logic + encryption |

### By Operating Principle

1. **Packers / Encryptors**
2. **Copy-protection** (media binding)
3. **Unauthorised Access Systems (UAS)** — password, binding, hardware key, key disk

---

## 2. Packers and Encryptors

Evolved from size-reduction tools into protection mechanisms.

### Techniques Used
- Data compression algorithms
- Data encryption (symmetric ciphers)
- Mutation / metamorphic code
- Code obfuscation (junk insertion, opaque predicates)
- OS / CPU undocumented feature exploitation

### Advantages
- High protection against algorithm analysis during the safe period
- Raises the bar significantly when combined with other methods

### Disadvantages
- Slows execution (decompression/decryption overhead)
- Complicates updates and patches
- Higher hardware requirements
- Ineffective alone for distribution control
- Short "safe lifetime" — eventually an unpacked version leaks

---

## 3. Copy-Protection Systems

Bind software to a specific physical medium (floppy, CD/DVD).

### Mechanism
- Unique physical properties are written to the distribution medium
- At runtime, a module reads and verifies these properties
- Properties may include: non-standard sector layout, hidden data, bad sectors

### Advantages / Disadvantages

| ✅ Pros | ❌ Cons |
|---|---|
| Hinders illegal copying | Slow deployment (physical media required) |
| Protects user's license | Extra hardware requirement (optical drive) |
| | Risk of media theft |
| | Drive/driver incompatibilities |

---

## 4. Unauthorised Access Systems (UAS)

### 4a. Password-based

Most common type. The program requests a serial / password at installation or launch.

**Check logic:** compare `hash(input)` against stored hash — only the hash is in the binary, not the plaintext.

| ✅ Pros | ❌ Cons |
|---|---|
| Easy to implement | Weak if check logic is simple |
| Network-transferable | User must remember password |
| No hardware needed | Single-use check leaves window for copying |
| Low cost | |

### 4b. Machine Binding

Reads unique hardware identifiers (CPU ID, MAC address, motherboard serial) and encodes them into the license.

**Weakness:** any hardware change triggers a false positive.

### 4c. Hardware Electronic Keys (dongles)

A physical USB/LPT/COM device contains the decryption key or performs part of the computation.

**Architecture:**
- **Memory-only dongles** — store decryption key; interceptable
- **Microprocessor dongles** — execute cryptographic operations internally; key never leaves device

| ✅ Pros | ❌ Cons |
|---|---|
| Very strong protection | Physical distribution required |
| Key never in RAM | Extra hardware cost |
| API for deep integration | Driver/compatibility issues |
| | Risk of dongle theft or loss |

### 4d. Key Disks (obsolete)

Key information stored on a specially formatted floppy/disk.
Almost identical pros/cons to hardware keys but now considered obsolete.

---

## 5. Effectiveness Metrics

### Applicability Indicators

| Category | Factors |
|---|---|
| **Technical** | Compatibility with protected software, system requirements, code volume |
| **Economic** | Piracy loss / profit ratio, cost of protection vs. damage avoided |
| **Organisational** | Software popularity, distribution conditions, uniqueness, threat level |

### Evaluation Criteria

- **Security** — resistance to copying, monitoring, and logical flaws
- **Attack resistance** — use of standard vs. novel mechanisms
- **Fault tolerance** — MTBF, false-positive rate
- **OS independence** — avoidance of undocumented OS features
- **Compatibility** — no conflicts with system software or hardware
- **User inconvenience** — setup complexity, documentation, update support
- **Side effects** — network load, CPU overhead, RAM usage
- **Cost** — cost/effectiveness, cost/damage ratios
- **Quality** — independent expert assessment, side-effect documentation

---

## Attacker vs. Defender Model

```
Developers                     Attackers
──────────────────────────────────────────────────────
Obfuscation algorithms         System monitoring
Mutation / polymorphism        Disassembly / decompilation
Compression & encryption       Algorithm analysis
Anti-debug techniques          Debugger usage
VM / CPU emulation             Decryption / decompression
Hardware key integration       Crypto-analysis
                               Code patching
         ◄── Dynamic equilibrium ──►
```

---

## Summary Table

| System Type | Copy Protection | Tamper Resistance | Ease of Use | Cost |
|---|---|---|---|---|
| Packer/Encryptor | ★★☆ | ★★★ | ★★★ | ★★★ |
| Copy-protection | ★★★ | ★★☆ | ★★☆ | ★★☆ |
| Password UAS | ★★☆ | ★☆☆ | ★★★ | ★★★ |
| Machine binding | ★★☆ | ★★☆ | ★★★ | ★★★ |
| Hardware key (MCU) | ★★★ | ★★★ | ★★☆ | ★☆☆ |
