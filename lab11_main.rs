/// Lab 11 — Code Obfuscation Techniques in Rust
///
/// Topic 1: Argument Count Obfuscation
///   • Dummy parameters
///   • Packed parameters (bit-packing two values into one integer)
///   • Variadic-style obfuscation (slice of boxed trait objects)
///
/// Topic 2: Code Scattering in Memory
///   • Function pointer dispatch (scatter logic across fn pointers)
///   • Dynamic dispatch via trait objects (runtime vtable)
///   • Runtime-generated logic via closures stored in Vec

// ---------------------------------------------------------------------------
// TOPIC 1 — ARGUMENT COUNT OBFUSCATION
// ---------------------------------------------------------------------------

// ── 1a. Dummy Parameters ───────────────────────────────────────────────────
//
// The function signature accepts more parameters than it actually uses.
// An analyst reversing the binary sees extra parameters that don't contribute
// to the output, increasing cognitive load.

/// Real logic: return a + b.
/// `_noise1` and `_noise2` are never used — they confuse the call-site analysis.
fn obf_add_dummy(a: i32, b: i32, _noise1: i32, _noise2: i32) -> i32 {
    a + b
}

// ── 1b. Packed Parameters ──────────────────────────────────────────────────
//
// Two 16-bit values are packed into a single 32-bit integer.
// The receiver must know the exact bit layout to unpack them.

/// Pack two i16 values into one i32.
fn pack(a: i16, b: i16) -> i32 {
    (((a as i32) & 0xFFFF) << 16) | ((b as i32) & 0xFFFF)
}

/// Unpack and add. The "real" parameters are hidden inside `packed`.
fn obf_add_packed(packed: i32) -> i32 {
    let a = ((packed >> 16) & 0xFFFF) as i16;
    let b = (packed & 0xFFFF) as i16;
    (a as i32) + (b as i32)
}

// ── 1c. Variadic-style Obfuscation via &[i32] ─────────────────────────────
//
// Rust does not have C-style va_list, but we can approximate the pattern
// by accepting a slice. Only the first two elements are used — the rest
// are decoys that match the spirit of variadic obfuscation.

/// Uses only args[0] and args[1]. Any additional values are noise.
fn obf_add_variadic(args: &[i32]) -> i32 {
    assert!(args.len() >= 2, "need at least 2 args");
    args[0] + args[1]
}

// ── 1d. Encoded / XOR-hidden parameter ────────────────────────────────────
//
// The actual value is XOR-encoded before being passed.
// The function decodes it on entry — harder to spot in a disassembly dump.

const PARAM_KEY: i32 = 0x_DEAD_BEEF_u32 as i32;

fn encode_param(v: i32) -> i32 { v ^ PARAM_KEY }
fn decode_param(v: i32) -> i32 { v ^ PARAM_KEY }  // XOR is self-inverse

/// Adds two *encoded* integers. Caller must encode, callee decodes.
fn obf_add_encoded(enc_a: i32, enc_b: i32) -> i32 {
    decode_param(enc_a) + decode_param(enc_b)
}

// ---------------------------------------------------------------------------
// TOPIC 2 — CODE SCATTERING IN MEMORY
// ---------------------------------------------------------------------------

// ── 2a. Function Pointer Dispatch ──────────────────────────────────────────
//
// The computation is split across multiple small functions.
// Each step is called through a pointer, breaking the linear disassembly flow.

fn step_increment(x: i32) -> i32 { x + 1 }
fn step_double(x: i32)    -> i32 { x * 2 }
fn step_square(x: i32)    -> i32 { x * x }
fn step_negate(x: i32)    -> i32 { -x    }

/// Pipeline of fn-pointer steps.  The list itself acts as a "dispatch table"
/// — identical in concept to a vtable or jump table found in obfuscated binaries.
fn scatter_compute(input: i32, pipeline: &[fn(i32) -> i32]) -> i32 {
    pipeline.iter().fold(input, |acc, f| f(acc))
}

// ── 2b. Trait Object (Dynamic Dispatch) ────────────────────────────────────
//
// Each transformation is a separate struct implementing a common trait.
// The Vec<Box<dyn Transform>> is allocated at runtime — the actual types are
// invisible to a static analyser without runtime profiling.

trait Transform {
    fn apply(&self, x: i32) -> i32;
    fn name(&self) -> &'static str;
}

struct Add(i32);
struct Mul(i32);
struct Xor(i32);
struct RotLeft(u32);   // rotate bits left

impl Transform for Add     { fn apply(&self, x: i32) -> i32 { x + self.0 }               fn name(&self) -> &'static str { "Add" } }
impl Transform for Mul     { fn apply(&self, x: i32) -> i32 { x * self.0 }               fn name(&self) -> &'static str { "Mul" } }
impl Transform for Xor     { fn apply(&self, x: i32) -> i32 { x ^ self.0 }               fn name(&self) -> &'static str { "Xor" } }
impl Transform for RotLeft { fn apply(&self, x: i32) -> i32 { x.rotate_left(self.0) }    fn name(&self) -> &'static str { "ROL" } }

/// Builds the pipeline at runtime — the exact chain is unknown at compile time.
fn build_dynamic_pipeline(seed: u32) -> Vec<Box<dyn Transform>> {
    // "seed" controls which transforms are selected — simulates a polymorphic
    // engine choosing its own instruction sequence.
    let mut pipeline: Vec<Box<dyn Transform>> = Vec::new();
    if seed & 0b0001 != 0 { pipeline.push(Box::new(Add(7)));      }
    if seed & 0b0010 != 0 { pipeline.push(Box::new(Xor(0x5A)));   }
    if seed & 0b0100 != 0 { pipeline.push(Box::new(Mul(3)));      }
    if seed & 0b1000 != 0 { pipeline.push(Box::new(RotLeft(4)));  }
    pipeline
}

fn run_dynamic_pipeline(input: i32, pipeline: &[Box<dyn Transform>]) -> i32 {
    pipeline.iter().fold(input, |acc, t| t.apply(acc))
}

// ── 2c. Closure-based Code Scatter ─────────────────────────────────────────
//
// Closures are allocated on the heap and stored in a Vec.
// Each closure captures different environment data — the "code" is truly
// scattered: one closure may live at 0x7f…, another at 0x6e…, etc.

fn build_closure_scatter(key: i32) -> Vec<Box<dyn Fn(i32) -> i32>> {
    vec![
        Box::new(move |x| x ^ key),
        Box::new(|x| x.wrapping_add(0x1337)),
        Box::new(|x| x.rotate_right(3)),
        Box::new(move |x| x.wrapping_mul(key.wrapping_add(1))),
    ]
}

fn run_closure_scatter(input: i32, closures: &[Box<dyn Fn(i32) -> i32>]) -> i32 {
    closures.iter().fold(input, |acc, f| f(acc))
}

// ---------------------------------------------------------------------------
// Demo helpers
// ---------------------------------------------------------------------------

fn separator(label: &str) {
    println!("\n─── {} {}", label, "─".repeat(55 - label.len().min(54)));
}

// ---------------------------------------------------------------------------
// main
// ---------------------------------------------------------------------------

fn main() {
    println!("=============================================================");
    println!("  Lab 11 — Code Obfuscation: Arg Obfuscation + Scattering");
    println!("=============================================================");

    // ── Topic 1 ──────────────────────────────────────────────────────────────

    separator("1a. Dummy Parameters");
    let result = obf_add_dummy(5, 3, 999, 12345);
    println!("  obf_add_dummy(5, 3, 999, 12345) = {}", result);
    println!("  Signature has 4 params; only first 2 are used.");

    separator("1b. Packed Parameters");
    let a: i16 = 5;
    let b: i16 = 3;
    let packed = pack(a, b);
    println!("  a={}, b={}", a, b);
    println!("  packed = 0x{:08X}  (a<<16 | b)", packed);
    println!("  obf_add_packed(packed) = {}", obf_add_packed(packed));

    separator("1c. Variadic-style (slice) Obfuscation");
    let args = [5, 3, 999, 888, 777];
    println!("  args = {:?}", args);
    println!("  obf_add_variadic(&args) = {}  (only [0]+[1] used)", obf_add_variadic(&args));

    separator("1d. XOR-encoded Parameters");
    let enc_a = encode_param(5);
    let enc_b = encode_param(3);
    println!("  encode_param(5) = 0x{:08X}", enc_a);
    println!("  encode_param(3) = 0x{:08X}", enc_b);
    println!("  obf_add_encoded(...) = {}", obf_add_encoded(enc_a, enc_b));

    // ── Topic 2 ──────────────────────────────────────────────────────────────

    separator("2a. Function Pointer Dispatch (scatter)");
    let pipeline: &[fn(i32) -> i32] = &[step_increment, step_double, step_square, step_negate];
    let input = 5;
    let output = scatter_compute(input, pipeline);
    println!("  Pipeline: increment → double → square → negate");
    println!("  Input  = {}", input);
    println!("  Output = {} (expected: -((5+1)*2)^2 = -144)", output);

    separator("2b. Dynamic Dispatch via Trait Objects");
    for seed in [0b0011u32, 0b0101, 0b1111] {
        let pipe = build_dynamic_pipeline(seed);
        let steps: Vec<&str> = pipe.iter().map(|t| t.name()).collect();
        let result = run_dynamic_pipeline(42, &pipe);
        println!("  seed=0b{:04b}  pipeline={:?}  f(42)={}", seed, steps, result);
    }

    separator("2c. Closure-based Code Scatter");
    let key = 0x_CAFE_i32;
    let closures = build_closure_scatter(key);
    println!("  key = 0x{:X}", key);
    let value = 0x_1234_i32;
    let result = run_closure_scatter(value, &closures);
    println!("  Input  = 0x{:08X}", value);
    println!("  Output = 0x{:08X}  (after XOR→add→ROR→mul)", result);
    // Verify determinism
    let again = run_closure_scatter(value, &closures);
    println!("  Deterministic? {}", if result == again { "YES ✓" } else { "NO ✗" });

    println!("\n=============================================================");
    println!("  Lab 11 complete.");
    println!("=============================================================");
}
