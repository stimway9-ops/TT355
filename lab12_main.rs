/// Lab 12 — Executable Packer, CrackMe & Anti-Debug in Rust
///
/// Part 1 — Simple XOR Executable Packer
///   • packer: reads a binary, XOR-encodes it, writes packed blob
///   • stub (unpacker): reads packed blob, decodes, writes temp file, executes
///
/// Part 2 — CrackMe
///   • XOR-obfuscated password check
///   • Password recovery helper (reverse engineer's perspective)
///
/// Part 3 — Anti-Debugging Primitives
///   • Timing-based debugger detection
///   • Linux: /proc/self/status TracerPid check
///   • Windows: IsDebuggerPresent via extern (compile-time gated)

use std::fs;
use std::io;
use std::time::Instant;

// ═══════════════════════════════════════════════════════════════════════════
// PART 1 — XOR PACKER
// ═══════════════════════════════════════════════════════════════════════════

const XOR_KEY: u8 = 0xAA;

/// Encrypt (or decrypt — XOR is symmetric) a byte buffer.
fn xor_transform(data: &mut [u8], key: u8) {
    for byte in data.iter_mut() {
        *byte ^= key;
    }
}

/// PACKER: reads `input_path`, XOR-encrypts the bytes, writes to `output_path`.
fn pack_binary(input_path: &str, output_path: &str) -> io::Result<()> {
    let mut data = fs::read(input_path)?;
    println!("  [packer] Read {} bytes from '{}'", data.len(), input_path);

    xor_transform(&mut data, XOR_KEY);

    fs::write(output_path, &data)?;
    println!("  [packer] Wrote packed blob ({} bytes) to '{}'", data.len(), output_path);
    Ok(())
}

/// STUB / UNPACKER: reads packed blob, decrypts, writes to a temp path, executes it.
fn unpack_and_run(packed_path: &str, unpacked_path: &str) -> io::Result<()> {
    let mut data = fs::read(packed_path)?;
    println!("  [stub] Read {} bytes from '{}'", data.len(), packed_path);

    xor_transform(&mut data, XOR_KEY);

    fs::write(unpacked_path, &data)?;
    println!("  [stub] Decrypted and wrote '{}' ({} bytes)", unpacked_path, data.len());

    // Make executable on Unix
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(unpacked_path)?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(unpacked_path, perms)?;
    }

    // Execute — in a real packer this would use exec() / CreateProcess
    let status = std::process::Command::new(unpacked_path).status();
    match status {
        Ok(s)  => println!("  [stub] Exit status: {}", s),
        Err(e) => println!("  [stub] Could not execute '{}': {}", unpacked_path, e),
    }
    Ok(())
}

/// Self-contained demo: pack this binary's own bytes, then "unpack" them.
fn demo_packer() {
    println!("\n  === XOR Packer Demo (in-memory) ===");
    let original: Vec<u8> = b"MAGIC_PAYLOAD: Hello from the packed binary!".to_vec();
    println!("  Original   ({:>3} B): {:?}", original.len(), String::from_utf8_lossy(&original));

    let mut packed = original.clone();
    xor_transform(&mut packed, XOR_KEY);
    println!("  Packed XOR ({:>3} B): {:02X?}", packed.len(), &packed[..8]);  // show first 8

    let mut unpacked = packed.clone();
    xor_transform(&mut unpacked, XOR_KEY);
    let recovered = String::from_utf8_lossy(&unpacked);
    println!("  Unpacked   ({:>3} B): {:?}", unpacked.len(), recovered);
    assert_eq!(original, unpacked, "Round-trip failed!");
    println!("  Round-trip verification: PASS ✓");

    // Optionally pack a real file if run from CLI with args
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 4 && args[1] == "pack" {
        match pack_binary(&args[2], &args[3]) {
            Ok(_)  => {},
            Err(e) => eprintln!("  pack error: {}", e),
        }
    } else if args.len() == 4 && args[1] == "unpack" {
        match unpack_and_run(&args[2], &args[3]) {
            Ok(_)  => {},
            Err(e) => eprintln!("  unpack error: {}", e),
        }
    } else {
        println!("\n  Usage: lab12 pack   <input_binary> <packed.bin>");
        println!("         lab12 unpack <packed.bin>    <output_binary>");
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// PART 2 — CRACKME
// ═══════════════════════════════════════════════════════════════════════════

const CHECK_MASK: u8 = 0x55;
/// Stored XOR-encoded expected values: each key[i] = password[i] ^ 0x55
const ENCODED_KEY: [u8; 5] = [72, 29, 7, 0, 91];

/// Check if the provided password is correct.
///
/// The actual comparison is:
///   input[i] ^ CHECK_MASK == ENCODED_KEY[i]
///
/// This means the stored data is the *encoded* password — a static analyser
/// won't see the plaintext password in the binary.
fn crackme_check(input: &str) -> bool {
    let bytes = input.as_bytes();
    if bytes.len() != ENCODED_KEY.len() {
        return false;
    }
    bytes.iter()
         .zip(ENCODED_KEY.iter())
         .all(|(&ch, &k)| (ch ^ CHECK_MASK) == k)
}

/// Recover the password by reversing the encoding (attacker's approach).
fn recover_password() -> String {
    ENCODED_KEY.iter()
               .map(|&k| (k ^ CHECK_MASK) as char)
               .collect()
}

fn demo_crackme() {
    println!("\n  === CrackMe Demo ===");
    println!("  Encoded key array : {:?}", ENCODED_KEY);
    println!("  Check mask        : 0x{:02X}", CHECK_MASK);

    // Correct password (would be unknown in a real CTF)
    let correct = recover_password();
    println!("  Recovered (RE)    : {:?}", correct);

    for candidate in [correct.as_str(), "wrong", "12345", "AAAAA"] {
        let ok = crackme_check(candidate);
        println!("  check({:>10}) = {} ({})",
            format!("{:?}", candidate),
            if ok { "PASS ✓" } else { "FAIL ✗" },
            if ok { "Access Granted" } else { "Access Denied" });
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// PART 3 — ANTI-DEBUG PRIMITIVES
// ═══════════════════════════════════════════════════════════════════════════

/// Timing-based debugger detection.
///
/// A debugger causes single-step overhead. If a trivial loop takes far longer
/// than expected, we assume a debugger is present.
fn timing_check() -> bool {
    let start = Instant::now();
    // trivial busy work
    let mut _sum: u64 = 0;
    for i in 0..10_000u64 { _sum = _sum.wrapping_add(i); }
    let elapsed = start.elapsed();

    // threshold: 10ms is generous; a real check would tune to nanoseconds
    let threshold = std::time::Duration::from_millis(10);
    elapsed > threshold
}

/// Linux-specific: read /proc/self/status and check TracerPid.
/// If TracerPid != 0, a process is ptrace()-ing us.
#[cfg(target_os = "linux")]
fn proc_tracer_pid_check() -> bool {
    if let Ok(status) = fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if line.starts_with("TracerPid:") {
                let pid_str = line["TracerPid:".len()..].trim();
                if let Ok(pid) = pid_str.parse::<u32>() {
                    return pid != 0;
                }
            }
        }
    }
    false
}

#[cfg(not(target_os = "linux"))]
fn proc_tracer_pid_check() -> bool { false }

/// Windows IsDebuggerPresent check (only compiled on Windows targets).
#[cfg(target_os = "windows")]
fn windows_debugger_check() -> bool {
    extern "system" { fn IsDebuggerPresent() -> i32; }
    unsafe { IsDebuggerPresent() != 0 }
}

#[cfg(not(target_os = "windows"))]
fn windows_debugger_check() -> bool { false }

fn demo_anti_debug() {
    println!("\n  === Anti-Debug Checks ===");

    let timing = timing_check();
    println!("  Timing check (>10ms overhead) : {}", if timing { "DEBUGGER DETECTED" } else { "Clean ✓" });

    let tracer = proc_tracer_pid_check();
    println!("  TracerPid check (Linux only)  : {}", if tracer { "DEBUGGER DETECTED" } else { "Clean ✓" });

    let win_dbg = windows_debugger_check();
    println!("  IsDebuggerPresent (Win only)  : {}", if win_dbg { "DEBUGGER DETECTED" } else { "Clean ✓" });

    let any = timing || tracer || win_dbg;
    if any {
        println!("\n  ⚠  Debugger detected — a real packer would exit or corrupt state here.");
    } else {
        println!("\n  All checks passed — no active debugger detected.");
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// main
// ═══════════════════════════════════════════════════════════════════════════

fn main() {
    println!("=============================================================");
    println!("  Lab 12 — Packer, CrackMe & Anti-Debug (Rust)");
    println!("=============================================================");

    demo_packer();
    demo_crackme();
    demo_anti_debug();

    println!("\n=============================================================");
    println!("  Lab 12 complete.");
    println!("=============================================================");
}
