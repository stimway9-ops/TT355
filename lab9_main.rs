/// Lab 9 — Binary File Structure & Reverse Engineering Demo
///
/// Topics covered:
///   1. PE / ELF binary file structure concepts (with field parsing)
///   2. Hello World program sections breakdown
///   3. Reverse-engineering primitives (XOR decode, simple disassembly table)

use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Section 1 — ELF header parsing (Linux)
// ---------------------------------------------------------------------------

/// ELF magic bytes
const ELF_MAGIC: [u8; 4] = [0x7f, b'E', b'L', b'F'];

#[derive(Debug)]
struct ElfInfo {
    is_valid: bool,
    bits: u8,        // 32 or 64
    endian: String,
    elf_type: String,
    machine: String,
    entry_point: u64,
}

fn parse_elf_header(bytes: &[u8]) -> ElfInfo {
    if bytes.len() < 64 || bytes[0..4] != ELF_MAGIC {
        return ElfInfo {
            is_valid: false,
            bits: 0,
            endian: "unknown".into(),
            elf_type: "unknown".into(),
            machine: "unknown".into(),
            entry_point: 0,
        };
    }

    let bits = if bytes[4] == 1 { 32 } else { 64 };
    let little_endian = bytes[5] == 1;
    let endian = if little_endian { "Little-Endian" } else { "Big-Endian" }.to_string();

    let read_u16 = |offset: usize| -> u16 {
        let raw = [bytes[offset], bytes[offset + 1]];
        if little_endian { u16::from_le_bytes(raw) } else { u16::from_be_bytes(raw) }
    };

    let read_u64 = |offset: usize| -> u64 {
        let raw: [u8; 8] = bytes[offset..offset + 8].try_into().unwrap_or([0; 8]);
        if little_endian { u64::from_le_bytes(raw) } else { u64::from_be_bytes(raw) }
    };

    let elf_type = match read_u16(16) {
        1 => "ET_REL  (relocatable)",
        2 => "ET_EXEC (executable)",
        3 => "ET_DYN  (shared object)",
        4 => "ET_CORE (core dump)",
        _ => "ET_UNKNOWN",
    }.to_string();

    let machine = match read_u16(18) {
        0x03 => "x86",
        0x28 => "ARM",
        0x3e => "x86-64",
        0xb7 => "AArch64",
        0xf3 => "RISC-V",
        _    => "Unknown ISA",
    }.to_string();

    let entry_point = if bits == 64 { read_u64(24) } else { read_u64(24) & 0xFFFF_FFFF };

    ElfInfo { is_valid: true, bits, endian, elf_type, machine, entry_point }
}

// ---------------------------------------------------------------------------
// Section 2 — Hello World sections breakdown (simulated)
// ---------------------------------------------------------------------------

#[derive(Debug)]
struct BinarySection {
    name: &'static str,
    start: usize,
    size: usize,
    description: &'static str,
    content_preview: &'static str,
}

fn simulate_hello_world_sections() -> Vec<BinarySection> {
    vec![
        BinarySection {
            name: ".text",
            start: 0x0000_1000,
            size: 0x0048,
            description: "Executable code — machine instructions for main()",
            content_preview: "55 48 89 E5 48 8D 3D .. .. .. .. E8 .. .. .. .. B8 00 00 00 00 5D C3",
        },
        BinarySection {
            name: ".rodata",
            start: 0x0000_2000,
            size: 0x000E,
            description: "Read-only data — string literals",
            content_preview: "48 65 6C 6C 6F 2C 20 57 6F 72 6C 64 21 00  →  \"Hello, World!\\0\"",
        },
        BinarySection {
            name: ".data",
            start: 0x0000_3000,
            size: 0x0008,
            description: "Initialized global/static variables",
            content_preview: "(empty for basic Hello World)",
        },
        BinarySection {
            name: ".bss",
            start: 0x0000_3008,
            size: 0x0000,
            description: "Uninitialized global/static variables (zeroed at load time)",
            content_preview: "(empty for basic Hello World)",
        },
        BinarySection {
            name: ".plt",
            start: 0x0000_1050,
            size: 0x0020,
            description: "Procedure Linkage Table — dynamic symbol resolution stubs",
            content_preview: "FF 25 .. .. .. .. 68 00 00 00 00 E9 ..",
        },
        BinarySection {
            name: ".got.plt",
            start: 0x0000_4000,
            size: 0x0018,
            description: "Global Offset Table (for PLT entries)",
            content_preview: "00 00 00 00 00 00 00 00  (resolved at runtime by ld.so)",
        },
        BinarySection {
            name: ".symtab",
            start: 0x0000_5000,
            size: 0x00B0,
            description: "Symbol table — function/variable names (debug builds)",
            content_preview: "main, _start, __libc_start_main, puts ...",
        },
    ]
}

// ---------------------------------------------------------------------------
// Section 3 — Reverse Engineering primitives
// ---------------------------------------------------------------------------

/// Mini disassembly table: opcode → mnemonic (subset of x86-64)
fn build_opcode_table() -> HashMap<u8, &'static str> {
    let mut map = HashMap::new();
    map.insert(0x55, "push rbp");
    map.insert(0x5D, "pop  rbp");
    map.insert(0xC3, "ret");
    map.insert(0x90, "nop");
    map.insert(0xCC, "int3  (breakpoint)");
    map.insert(0xEB, "jmp  rel8");
    map.insert(0x74, "je   rel8");
    map.insert(0x75, "jne  rel8");
    map.insert(0x39, "cmp  r/m32, r32");
    map.insert(0x85, "test r/m32, r32");
    map.insert(0x31, "xor  r/m32, r32");
    map.insert(0x89, "mov  r/m, r");
    map.insert(0x8B, "mov  r, r/m");
    map.insert(0xB8, "mov  eax, imm32");
    map.insert(0xE8, "call rel32");
    map.insert(0xFF, "call/jmp r/m (prefix)");
    map
}

/// Naïve single-byte disassembler for demo purposes
fn naive_disassemble(bytes: &[u8]) {
    let table = build_opcode_table();
    println!("  Offset  Hex   Mnemonic");
    println!("  ------  ----  --------------------------");
    for (i, &byte) in bytes.iter().enumerate() {
        let mnemonic = table.get(&byte).unwrap_or(&"<data/prefix>");
        println!("  {:04x}    {:02X}    {}", i, byte, mnemonic);
    }
}

/// XOR decode — reverses simple single-byte XOR obfuscation
fn xor_decode(data: &[u8], key: u8) -> Vec<u8> {
    data.iter().map(|b| b ^ key).collect()
}

/// Simulate the crackme-style check analysis:
/// Original: input[i] ^ 0x55 == key[i]  →  input[i] = key[i] ^ 0x55
fn recover_crackme_password() -> String {
    let key: [u8; 5] = [72, 29, 7, 0, 91];
    key.iter().map(|&k| (k ^ 0x55) as char).collect()
}

// ---------------------------------------------------------------------------
// Section 4 — PE header fields (Windows)
// ---------------------------------------------------------------------------

fn describe_pe_structure() {
    println!("\n  PE (Portable Executable) — Windows binary format");
    println!("  ┌─────────────────────────────────────────────────┐");
    println!("  │  DOS Header      (64 bytes, starts with 'MZ')  │");
    println!("  │  DOS Stub        (legacy 16-bit stub code)      │");
    println!("  │  PE Signature    ('PE\\0\\0')                     │");
    println!("  │  COFF Header     (machine, sections, timestamp) │");
    println!("  │  Optional Header (entry point, image base, RVA) │");
    println!("  │  Section Table   (array of IMAGE_SECTION_HEADER)│");
    println!("  │─────────────────────────────────────────────────│");
    println!("  │  .text   — code                                 │");
    println!("  │  .rdata  — read-only data (strings, imports)    │");
    println!("  │  .data   — initialized variables                │");
    println!("  │  .bss    — uninitialized variables              │");
    println!("  │  .idata  — import directory (DLL references)    │");
    println!("  │  .edata  — export directory                     │");
    println!("  │  .rsrc   — resources (icons, dialogs, etc.)     │");
    println!("  │  .reloc  — base relocation table                │");
    println!("  └─────────────────────────────────────────────────┘");
}

// ---------------------------------------------------------------------------
// main
// ---------------------------------------------------------------------------

fn main() {
    println!("=============================================================");
    println!("  Lab 9 — Binary File Structure & Reverse Engineering (Rust)");
    println!("=============================================================\n");

    // -- ELF header parse on self (/proc/self/exe if on Linux) ----------------
    println!("─── Part 1: ELF Header Parsing ───────────────────────────────");
    #[cfg(target_os = "linux")]
    {
        match std::fs::read("/proc/self/exe") {
            Ok(bytes) => {
                let info = parse_elf_header(&bytes);
                if info.is_valid {
                    println!("  Parsing current executable:");
                    println!("  Bits        : {}", info.bits);
                    println!("  Endian      : {}", info.endian);
                    println!("  Type        : {}", info.elf_type);
                    println!("  Machine ISA : {}", info.machine);
                    println!("  Entry point : 0x{:016X}", info.entry_point);
                } else {
                    println!("  Not a valid ELF binary.");
                }
            }
            Err(e) => println!("  Could not read self: {e}"),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        println!("  (ELF live parse only available on Linux)");
        // Demonstrate with a synthetic minimal ELF header blob
        let synthetic_elf: Vec<u8> = {
            let mut v = vec![0u8; 64];
            v[0] = 0x7f; v[1] = b'E'; v[2] = b'L'; v[3] = b'F';
            v[4] = 2;    // 64-bit
            v[5] = 1;    // little-endian
            v[16] = 2;   // ET_EXEC
            v[18] = 0x3e; // x86-64
            // entry point at 0x401000
            v[24..32].copy_from_slice(&0x0000_0000_0040_1000u64.to_le_bytes());
            v
        };
        let info = parse_elf_header(&synthetic_elf);
        println!("  Synthetic ELF header:");
        println!("  Bits        : {}", info.bits);
        println!("  Endian      : {}", info.endian);
        println!("  Type        : {}", info.elf_type);
        println!("  Machine ISA : {}", info.machine);
        println!("  Entry point : 0x{:016X}", info.entry_point);
    }

    // -- PE structure -------------------------------------------------------
    println!("\n─── Part 2: PE (Windows) Binary Structure ─────────────────────");
    describe_pe_structure();

    // -- Hello World sections -----------------------------------------------
    println!("\n─── Part 3: Hello World — Binary Sections Breakdown ───────────");
    let sections = simulate_hello_world_sections();
    println!("  {:<12} {:<12} {:<8} Description", "Section", "VirtAddr", "Size");
    println!("  {}", "-".repeat(70));
    for s in &sections {
        println!("  {:<12} 0x{:08X}   0x{:04X}  {}", s.name, s.start, s.size, s.description);
    }
    println!();
    for s in &sections {
        if !s.content_preview.is_empty() && s.content_preview != "(empty for basic Hello World)" {
            println!("  {} → {}", s.name, s.content_preview);
        }
    }

    // -- Naive disassembler -------------------------------------------------
    println!("\n─── Part 4: Naive x86-64 Disassembler Demo ────────────────────");
    // Bytes of a real minimal function: push rbp / mov rbp,rsp / ... / pop rbp / ret
    let sample_bytes: &[u8] = &[0x55, 0x89, 0xE5, 0xB8, 0x00, 0x00, 0x00, 0x00, 0x5D, 0xC3];
    println!("  Input bytes: {:02X?}", sample_bytes);
    println!();
    naive_disassemble(sample_bytes);

    // -- XOR decode ---------------------------------------------------------
    println!("\n─── Part 5: XOR Obfuscation / Deobfuscation ───────────────────");
    let plaintext = b"Hello, World!";
    let key: u8 = 0x42;
    let encrypted: Vec<u8> = xor_decode(plaintext, key);
    let decrypted: Vec<u8> = xor_decode(&encrypted, key);

    println!("  Key         : 0x{:02X}", key);
    println!("  Plaintext   : {:?}", std::str::from_utf8(plaintext).unwrap());
    println!("  Encrypted   : {:02X?}", encrypted);
    println!("  Decrypted   : {:?}", std::str::from_utf8(&decrypted).unwrap());

    // -- Crackme password recovery ------------------------------------------
    println!("\n─── Part 6: CrackMe Password Recovery ─────────────────────────");
    println!("  Encoded key array  : [72, 29, 7, 0, 91]");
    println!("  Check logic        : input[i] ^ 0x55 == key[i]");
    println!("  Reverse operation  : input[i] = key[i] ^ 0x55");
    let recovered = recover_crackme_password();
    println!("  Recovered password : {:?}", recovered);

    println!("\n=============================================================");
    println!("  Lab 9 complete.");
    println!("=============================================================");
}
