//! Unit tests for LLVM IR lowering, bounds-check elision, SoA structs, SSO strings, and region escape rules.

    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    /// Lowers without a `source_filename`; the driver passes the real name to `lower_with_source`.
    /// Tests lower as the module `test`, so a function `f` lands at `@archx_fn_4_test_1_f`.
    fn lower(program: &crate::ast::Program) -> Result<String> {
        lower_with_source(program, "test", None, SymbolVisibility::Default)
    }

    fn lower_src(src: &str) -> Result<String> {
        let toks = Lexer::new(src).tokenize()?;
        let prog = Parser::new(toks, crate::dialect::Dialect::Native).parse_program()?;
        lower(&prog)
    }

    fn lower_src_dialect(src: &str, dialect: crate::dialect::Dialect) -> Result<String> {
        let toks = Lexer::new(src).tokenize()?;
        let mut prog = Parser::new(toks, dialect).parse_program()?;
        // `parse_program` stamps `Native` as a placeholder for the driver to overwrite (it owns
        // the CLI override); a direct lowering must set the dialect itself or compat programs
        // lower with native rules (e.g. `2 ** 100` stays i64-checked instead of growing).
        prog.dialect = crate::dialect::DialectSpec {
            dialect,
            version: crate::dialect::DIRECTIVE_VERSION,
            source: crate::dialect::DialectSource::Directive,
        };
        lower(&prog)
    }

    /// Asserts AX-020's invariant on a lowered module: every `@archx_*` runtime *define* has at
    /// least one caller in the same module (helper→helper references count — the emission
    /// fixpoint covers them). A define with zero callers is dead code: LLVM's globaldce strips
    /// it, so it costs IR size and clang time and historically hid whole-family over-emission.
    fn assert_no_dead_runtime_defines(ir: &str) {
        let mut defines = Vec::new();
        for line in ir.lines() {
            if !line.starts_with("define ") {
                continue;
            }
            let Some(at) = line.find('@') else { continue };
            let Some(end) = line[at..].find('(').map(|e| at + e) else { continue };
            defines.push(&line[at + 1..end]);
        }
        for name in defines {
            if name == "main" {
                continue; // the entry point is called by the OS, not from inside the module
            }
            let needle = format!("@{name}(");
            let refs = ir.matches(&needle).count();
            assert!(
                refs > 1,
                "dead runtime define @{name}: emitted but never called (the define line is the only occurrence)"
            );
        }
    }

    /// AX-020's invariant, pinned: runtime helpers are emitted reference-driven, so no module
    /// carries a dead `@archx_*` define. Regressions this catches: the bigint family was emitted
    /// wholesale on one flag (a pow-only program dragged in add/sub/mul/divmod/…), and a
    /// vestigial `used_str_find ⇒ used_str_eq` derivation emitted `archx_str_eq` uncalled.
    #[test]
    fn emitted_runtime_helpers_are_all_referenced() {
        let native_cases = [
            "fn main() -> int:\n    print(\"hello\")\n    return 0\n",
            "fn main() -> int:\n    let xs = [1, 2, 3]\n    let d = {\"a\": 1}\n    xs.append(4)\n    print(xs, d[\"a\"], len(xs))\n    return 0\n",
            "fn main() -> int:\n    let s = \"hello world\"\n    print(s.upper(), s[0:5], s.find(\"o\"), s.startswith(\"he\"))\n    return 0\n",
            "fn main() -> int:\n    let xs = [3, 1, 2]\n    let ys = sorted(xs)\n    let total = sum([x * x for x in ys])\n    print(ys, total)\n    return 0\n",
        ];
        for src in native_cases {
            assert_no_dead_runtime_defines(&lower_src(src).unwrap());
        }
        let compat_cases = [
            "print(2 ** 100)\nprint(len('héllo'))\n",
            "x = 1\nx = 'two'\nprint(x, [1, 'two', 3.0])\n",
            // Compare-only bigint: no to_str path, so neither str_from_int nor str_from_slice
            // may be emitted (the `used_bigint ⇒ str_from_slice` forcing was removed for this).
            "print(2 ** 100 > 2 ** 99)\n",
        ];
        for src in compat_cases {
            assert_no_dead_runtime_defines(
                &lower_src_dialect(src, crate::dialect::Dialect::Compat).unwrap(),
            );
        }

        // The pinpoint: a pow-only compat program emits `archx_bigint_pow` but must NOT carry the
        // rest of the family (per-helper emission, not wholesale).
        let ir = lower_src_dialect("print(2 ** 100)\n", crate::dialect::Dialect::Compat).unwrap();
        assert!(
            ir.contains("@archx_bigint_pow("),
            "pow was used but its helper is missing:\n{ir}"
        );
        assert!(
            !ir.contains("define private fastcc %ArchxBig @archx_bigint_add("),
            "an unreferenced bigint define was emitted:\n{ir}"
        );
    }

    #[test]
    fn pub_fn_gets_external_linkage_and_a_module_qualified_name() {
        let src = concat!(
            "pub fn answer() -> int:\n    return 42\n\n",
            "fn helper() -> int:\n    return 1\n\n",
            "fn main() -> int:\n    return answer() + helper()\n",
        );
        let ir = lower_src(src).unwrap();
        // `pub` is the interface: external linkage, stable module-qualified ABI name (AX-031).
        assert!(
            ir.contains("define fastcc i64 @archx_fn_4_test_6_answer("),
            "pub fn must be externally visible: {ir}"
        );
        // Private stays internal — unreachable from another object, discardable by the linker.
        assert!(
            ir.contains("define internal fastcc i64 @archx_fn_4_test_6_helper("),
            "private fn must keep internal linkage: {ir}"
        );
        // Calls resolve to the same qualified name on both sides.
        assert!(ir.contains("call fastcc i64 @archx_fn_4_test_6_answer()"), "{ir}");
    }

    #[test]
    fn lto_hidden_visibility_marks_exported_symbols() {
        // AX-035: with `SymbolVisibility::Hidden` the `-fvisibility=hidden` equivalent lands in
        // the IR itself — a `pub fn` links across modules but the LTO internalize pass may
        // discard its out-of-line copy once callers are inlined. Private and `main` are
        // untouched.
        let src = concat!(
            "pub fn answer() -> int:\n    return 42\n\n",
            "fn helper() -> int:\n    return 1\n\n",
            "fn main() -> int:\n    return answer() + helper()\n",
        );
        let toks = Lexer::new(src).tokenize().unwrap();
        let prog = Parser::new(toks, crate::dialect::Dialect::Native)
            .parse_program()
            .unwrap();
        let ir = lower_with_source(&prog, "test", None, SymbolVisibility::Hidden).unwrap();
        assert!(
            ir.contains("define hidden fastcc i64 @archx_fn_4_test_6_answer("),
            "pub fn must be hidden under LTO: {ir}"
        );
        assert!(
            ir.contains("define internal fastcc i64 @archx_fn_4_test_6_helper("),
            "private fn stays internal: {ir}"
        );
        assert!(
            ir.contains("define i32 @main("),
            "the entry point keeps default visibility: {ir}"
        );
        // The default mode is unchanged (pinned by the AX-031 test above, which asserts the
        // plain `define fastcc` spelling).
    }

    #[test]
    fn mangled_names_are_module_qualified_stable_and_unambiguous() {
        use super::{mangle, mangle_method};
        assert_eq!(mangle("util", "answer"), "@archx_fn_4_util_6_answer");
        assert_eq!(mangle("pkg.tools", "run"), "@archx_fn_3_pkg_5_tools_3_run");
        // Every segment is length-prefixed, so module names with dots or underscores cannot
        // collide: `a_b.c` and `a.b_c` encode differently.
        assert_ne!(mangle("a_b.c", "f"), mangle("a.b_c", "f"));
        // A file stem that is not an identifier still yields a valid symbol.
        assert_eq!(mangle("my-app", "main_"), "@archx_fn_6_my_app_5_main_");
        assert_eq!(
            mangle_method("util", "Point", "get"),
            "@archx_method_4_util_5_Point_3_get"
        );
        // The method decoder recovers the struct name from any module depth.
        assert_eq!(
            crate::codegen::methods::extract_struct_from_mangled(&mangle_method(
                "pkg.tools", "Point", "get",
            )),
            "Point"
        );
    }

    #[test]
    fn the_module_name_qualifies_every_emitted_symbol() {
        let src = "fn f() -> int:\n    return 1\n\nfn main() -> int:\n    return f()\n";
        let toks = Lexer::new(src).tokenize().unwrap();
        let prog = Parser::new(toks, crate::dialect::Dialect::Native)
            .parse_program()
            .unwrap();
        let ir = lower_with_source(&prog, "pkg.tools", None, SymbolVisibility::Default).unwrap();
        assert!(ir.contains("@archx_fn_3_pkg_5_tools_1_f("), "{ir}");
        // The entry point is the C ABI and is never mangled.
        assert!(ir.contains("define i32 @main("), "{ir}");
    }

    #[test]
    fn lowers_hello_world_to_llvm_ir() {
        let ir = lower_src("func main():\n    print(\"Hello, Archx!\")\n").unwrap();
        assert!(ir.contains("define i32 @main(i32 %argc, ptr %argv)"));
        assert!(ir.contains("Hello, Archx!"));
        assert!(ir.contains("call i32 (ptr, ...) @printf"));
    }

    // ---- AX-022: explicit safety opt-outs --------------------------------------------------

    /// Splits emitted IR into `define ...` chunks and returns the one defining `name`.
    fn fn_ir<'a>(ir: &'a str, name: &str) -> &'a str {
        let needle = format!("@archx_fn_4_test_{}_{name}(", name.len());
        let mut start = None;
        let mut spans = Vec::new();
        for (i, _) in ir.match_indices("\ndefine ") {
            spans.push(i + 1);
        }
        spans.push(ir.len());
        for w in spans.windows(2) {
            let chunk = &ir[w[0]..w[1]];
            if chunk.contains(&needle) {
                start = Some(chunk);
                break;
            }
        }
        start.unwrap_or_else(|| panic!("no function chunk for {name}"))
    }

    #[test]
    fn safety_opt_outs_remove_the_checks_in_that_function_only() {
        let src = "\
@archx.unsafe(\"i < n and n == len(xs) at the call site\")
@archx.boundscheck(False)
@archx.overflow(assume)
fn fast(xs: list[int], n: int) -> int:
    acc = 0
    i = 0
    while i < n:
        acc = acc + xs[i]
        i = i + 1
    return acc

fn slow(xs: list[int], n: int) -> int:
    acc = 0
    i = 0
    while i < n:
        acc = acc + xs[i]
        i = i + 1
    return acc

fn main() -> int:
    xs = [1, 2, 3]
    print(fast(xs, 3))
    print(slow(xs, 3))
    return 0
";
        let ir = lower_src(src).unwrap();
        let fast = fn_ir(&ir, "fast");
        assert!(!fast.contains("archx_bounds_fail"), "fast kept a bounds check:\n{fast}");
        assert!(!fast.contains("with.overflow"), "fast kept a trapping op:\n{fast}");
        assert!(fast.contains(" mul i64 ") || fast.contains(" add i64 "), "fast must use plain wrapping ops:\n{fast}");
        let slow = fn_ir(&ir, "slow");
        assert!(slow.contains("with.overflow"), "slow lost its trapping ops");
        // The artifact records the trade (AX-022 manifest-in-IR).
        assert!(ir.contains("archx.safety_optouts\", !\"boundscheck,overflow_assume\""));
    }

    #[test]
    fn overflow_assume_never_emits_nsw() {
        // The safe form of "assume": wrapping is defined, `nsw` would make a violated promise
        // poison. The plain op must carry no flags.
        let src = "\
@archx.unsafe(\"values stay below 2^62 by construction\")
@archx.overflow(assume)
fn mix(a: int, b: int) -> int:
    return a * b + a

fn main() -> int:
    print(mix(3, 4))
    return 0
";
        let ir = lower_src(src).unwrap();
        let mix = fn_ir(&ir, "mix");
        assert!(!mix.contains("nsw"), "assume emitted poison-capable flags:\n{mix}");
    }

    #[test]
    fn lowers_recursion_and_arithmetic_with_fastcc() {
        let src = "\
func fib(n: int) -> int:
    if n <= 1:
        return n
    return fib(n - 1) + fib(n - 2)

func main():
    print(fib(10))
";
        let ir = lower_src(src).unwrap();
        assert!(ir.contains("define internal fastcc i64 @archx_fn_4_test_3_fib(i64 %arg.n)"));
        assert!(ir.contains("icmp sle i64"));
        // AX-002: integer arithmetic is trapping. `n - 1` and the `+` in `fib(n-1) + fib(n-2)`
        // must go through the overflow-checking intrinsics, never a bare wrapping `add`/`sub`.
        assert!(ir.contains("@llvm.ssub.with.overflow.i64"));
        assert!(ir.contains("@llvm.sadd.with.overflow.i64"));
        assert!(ir.contains("@archx_int_overflow_fail"));
        assert!(!ir.contains(" = sub i64 "));
    }

    #[test]
    fn bounds_checks_elided_for_proven_range_and_sized_arrays() {
        let src = "\
func sum_slice(xs: [int]) -> int:
    let total = 0
    for i in 0..len(xs):
        total += xs[i]
    return total

func combine(n: int) -> int:
    let a = [1; n]
    let b = [0; n]
    for i in 0..n:
        b[i] = a[i] * 3
    return sum_slice(b)

func main():
    let lit = [10, 20, 30]
    print(lit[2] + combine(16))
";
        let ir = lower_src(src).unwrap();
        assert!(
            !ir.contains("@archx_bounds_fail"),
            "all array accesses in proven loops and literal constants must elide bounds checks:\n{ir}"
        );
    }

    #[test]
    fn bounded_loop_proofs_are_attached_to_ir_and_metadata() {
        // AX-068: the `sum_squares` multiply is proven no-overflow with an exact interval
        // witness; the loop-bound array access elides its check with a loop-bound proof. Both
        // citations are inline on the IR value/check and mirrored in `!archx.proofs`.
        let src = "\
fn sum_squares(n: int) -> int:
    acc = 0
    for i in 0..1000:
        acc = acc + i * i
    return acc

fn total(xs: list[int]) -> int:
    s = 0
    for i in 0..len(xs):
        s = s + xs[i]
    return s

fn main() -> int:
    a = [1, 2, 3]
    print(sum_squares(10), total(a), a[2])
    return 0
";
        let ir = lower_src(src).unwrap();
        let mul_line = ir
            .lines()
            .find(|line| line.contains("mul nsw i64"))
            .unwrap_or_else(|| panic!("no proven mul in:\n{ir}"));
        assert!(
            mul_line.contains("archx.proof kind=no-overflow")
                && mul_line.contains("detail=*: [0, 999] * [0, 999]"),
            "bounded multiply must cite a no-overflow proof with its range witness:\n{mul_line}\n{ir}"
        );
        assert!(
            ir.contains("site=bounds-elided")
                && ir.contains("archx.proof kind=loop-bound value=bounds:xs[i] site=bounds-elided"),
            "loop-bound array access must cite a loop-bound proof:\n{ir}"
        );
        assert!(
            ir.contains("archx.proof kind=range value=bounds:a[2] site=bounds-elided"),
            "constant in-range index must cite a range proof:\n{ir}"
        );
        assert!(ir.contains("!archx.proofs = !{"), "missing proof metadata:\n{ir}");
        assert!(ir.contains("!\"kind\", !\"no-overflow\""), "missing no-overflow metadata:\n{ir}");
        for line in ir.lines() {
            let code = line.split(';').next().unwrap_or("");
            if code.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|t| t == "nsw" || t == "nuw") {
                assert!(
                    line.contains("archx.proof"),
                    "unproven flagged instruction escaped the audit:\n{line}"
                );
            }
        }
    }

    #[test]
    fn safety_opt_out_is_marked_separately_from_proofs() {
        // AX-022 trade must remain auditable but is never mislabelled as a proof (AX-068).
        let src = "\
@archx.unsafe(\"caller guarantees i < len(xs)\")
@archx.boundscheck(False)
fn get(xs: list[int], i: int) -> int:
    return xs[i]

fn main() -> int:
    let a = [1, 2, 3]
    print(get(a, 1))
    return 0
";
        let ir = lower_src(src).unwrap();
        assert!(ir.contains("; archx.optout rule=boundscheck"), "{ir}");
        assert!(ir.contains("archx.safety_optouts\", !\"boundscheck\""), "{ir}");
        let get_chunk = fn_ir(&ir, "get");
        assert!(
            !get_chunk.contains("site=bounds-elided"),
            "an unsafe opt-out must not be reported as a compiled proof:\n{get_chunk}"
        );
    }

    #[test]
    fn bounds_check_emitted_for_unproven_dynamic_index() {
        let src = "\
func get_at(xs: [int], k: int) -> int:
    return xs[k]

func main():
    let xs = [1, 2, 3]
    print(get_at(xs, 1))
";
        let ir = lower_src(src).unwrap();
        assert!(ir.contains("@archx_bounds_fail"));
    }

    #[test]
    fn compile_time_rejects_constant_oob_and_negative_repeat() {
        let oob = lower_src("func main():\n    let xs = [1, 2]\n    print(xs[2])\n").unwrap_err();
        assert!(oob.message.contains("out of bounds"));

        let neg = lower_src("func main():\n    let xs = [0; -3]\n    print(len(xs))\n").unwrap_err();
        assert!(neg.message.contains("negative"));
    }

    #[test]
    fn sso_strings_and_soa_structs_lower_cleanly() {
        let src = "\
struct Body:
    x: int
    vx: int

func main():
    let s = \"hello\"
    let bodies = [Body(1, 2); 64]
    for i in 0..64:
        bodies[i].x += bodies[i].vx
    print(s)
    print(bodies[0].x)
";
        let ir = lower_src(src).unwrap();
        assert!(
            !ir.contains("@archx_str_clone"),
            "short SSO literal must not heap-allocate:\n{ir}"
        );
        assert!(
            !ir.contains("%ArchxVec"),
            "non-escaping [Body; 64] should lower to transparent SoA planes without %ArchxVec:\n{ir}"
        );
    }

    #[test]
    fn region_rejects_escape_to_outer_variable() {
        let src = "\
func main():
    let outer = [1, 2]
    region:
        let tmp = [3, 4]
        outer = tmp
    print(len(outer))
";
        let err = lower_src(src).unwrap_err();
        assert!(err.message.contains("region"));
    }

    #[test]
    fn pythonic_float_soa_range_methods_and_io_lower_cleanly() {
        let src = "\
class Body:
    x: float
    vx: float

    def speed(self) -> float:
        return abs(self.vx)

def step_bodies(n: int) -> float:
    bodies = [Body(0.0, 1.5)] * n
    total = 0.0
    for i in range(n):
        bodies[i].x += bodies[i].speed()
        total += bodies[i].x
    return total

line = input()
val = step_bodies(16)
print(f\"{line}:{val}\", end=\"\\n\")
";
        let ir = lower_src(src).unwrap();
        assert!(
            !ir.contains("%ArchxVec"),
            "Pythonic `[Body(0.0, 1.5)] * n` with read-only method should use SoA float planes:\n{ir}"
        );
        assert!(
            !ir.contains("@archx_bounds_fail"),
            "Pythonic `for i in range(n):` over `[Body(...)] * n` must elide bounds checks:\n{ir}"
        );
        assert!(ir.contains("@archx_input"));
    }

/// One program per runtime subsystem (AX-009).
///
/// The v0.9.1 `%` bug and the `%ArchxAny` binop bug were both *shape* bugs: the emitted text was
/// plausible but ill-formed, and nothing fed it to an IR verifier until a program happened to
/// exercise that path. This corpus is lowered by the unit test below; the emitted modules are written
/// to `ci/out/runtime-corpus/` so `ci/verify_ir.sh` can verify the same sources with a real frontend.
const RUNTIME_CORPUS: [(&str, &str); 9] = [
    (
        "ints_and_floats",
        "func main():\n    let a = 6\n    let b = 4\n    print(a % b, a / b, 2 ** 10, 1.5 % 1.0)\n",
    ),
    (
        "lists_and_strings",
        "func main():\n    let xs = [3, 1, 2]\n    push(xs, 9)\n    print(xs, len(xs), \"ab\" + \"cd\", \"ab\" == \"cd\")\n",
    ),
    (
        "dict_and_set",
        "def main():\n    counts = {}\n    counts[\"a\"] = 1\n    counts[\"b\"] = 2\n    seen = {1, 2}\n    seen.add(3)\n    print(counts[\"a\"], len(seen), 1 in seen)\n",
    ),
    (
        "any_engine",
        "def inspect_val(x):\n    if isinstance(x, int):\n        return x + 1\n    return x\n\ndef main():\n    hello = {\"data\": [\"Archx\", 18], \"age\": 18}\n    name = \"Abdullah\"\n    name = 18\n    print(hello[\"age\"], name, type(name), inspect_val(name))\n",
    ),
    (
        "regions",
        "func main():\n    with region:\n        let xs = [1, 2, 3]\n        print(len(xs))\n",
    ),
    (
        "structs_and_soa",
        "struct Body:\n    x: float\n    y: float\n\nfunc main():\n    let bodies = [Body(1.0, 2.0); 4]\n    let total = 0.0\n    for i in 0..len(bodies):\n        total += bodies[i].x + bodies[i].y\n    print(total)\n",
    ),
    (
        "tuples_optionals_enums_match",
        "enum Shape:\n    Circle(float)\n    Rect(float, float)\n\ndef area(s: Shape) -> float:\n    match s:\n        case Shape.Circle(r):\n            return 3.0 * r * r\n        case Shape.Rect(w, h):\n            return w * h\n        case _:\n            return 0.0\n\nfunc main():\n    print(area(Shape.Circle(2.0)), area(Shape.Rect(2.0, 3.0)))\n",
    ),
    (
        "comprehensions_sort_zip_generics",
        "def ident[T](x: T) -> T:\n    return x\n\nfunc main():\n    let squares = [x * x for x in range(6) if x % 2 == 0]\n    let total = sum(x * 2 for x in range(4))\n    let pairs = 0\n    for a, b in zip([1, 2], [3, 4]):\n        pairs += a + b\n    print(squares, total, pairs, ident(7))\n",
    ),
    (
        "input_and_errors",
        "func main():\n    let line = input(\"prompt: \")\n    assert len(line) >= 0\n    print(line)\n",
    ),
];

    #[test]
    fn every_runtime_feature_lowers_to_ir() {
        let dir = std::path::Path::new("ci/out/runtime-corpus");
        std::fs::create_dir_all(dir).expect("create the runtime corpus directory");
        for (name, src) in RUNTIME_CORPUS {
            let ir = lower_src(src).unwrap_or_else(|e| panic!("`{name}` must lower to IR: {e}"));
            assert!(
                ir.contains("define i32 @main(i32 %argc, ptr %argv)"),
                "`{name}` must produce a main entry point:\n{ir}"
            );
            assert!(
                ir.contains("; archx.dialect=native"),
                "`{name}` must carry the dialect flag:\n{ir}"
            );
            std::fs::write(dir.join(format!("{name}.ll")), ir).expect("write the corpus module");
        }
    }

    #[test]
    fn adaptive_engine_specializes_static_dict_without_any_overhead() {
        let src = "\
counts = {}
counts[\"archx\"] = 10
counts[\"llvm\"] = 20
counts[\"archx\"] += 5
seen = {1, 2, 3}
seen.add(4)
xs = [10, 20, 30, 40, 50]
sub = xs[1:4]
print(counts[\"archx\"], len(seen), sub[-1])
";
        let ir = lower_src(src).unwrap();
        assert!(
            ir.contains("@archx_dict_upsert_str"),
            "homogeneous str->int dict must specialize to Planar SIMD str SwissTable:\n{ir}"
        );
        assert!(
            !ir.contains("%ArchxAny"),
            "statically specialized dict/set/slice code must emit zero %ArchxAny overhead:\n{ir}"
        );
    }

    #[test]
    fn adaptive_engine_promotes_mixed_literals_and_rebinding_to_any() {
        let src = "\
def inspect_val(x):
    if isinstance(x, int):
        return x + 1
    return x

hello = {\"data\": [\"Archx\", 18, \"legal\"], \"age\": 18}
name = \"Abdullah\"
name = 18
print(hello[\"data\"][0], hello[\"age\"], name, type(name), inspect_val(name))
";
        let ir = lower_src(src).unwrap();
        assert!(
            ir.contains("@archx_dict_upsert_str"),
            "`hello` has homogeneous `str` keys so keys stay specialized `dict[str, any]`:\n{ir}"
        );
        assert!(
            ir.contains("%ArchxAny"),
            "mixed-value dict + type-rebound `name` + untyped `def` must lower via %ArchxAny:\n{ir}"
        );
    }

    #[test]
    fn tuples_optionals_enums_and_match_compile_without_any_overhead() {
        let src = "\
enum Shape:
    Circle(float)
    Rect(float, float)
    Empty

def div_opt(a: int, b: int) -> int | None:
    if b == 0:
        return None
    return a // b

def area(s: Shape) -> float:
    match s:
        case Shape.Circle(r) if r > 0.0:
            return 3.0 * r * r
        case Shape.Circle(_):
            return 0.0
        case Shape.Rect(w, h):
            return w * h
        case Shape.Empty:
            return 0.0

def main():
    pair = (10, 20)
    x, y = pair
    q = div_opt(x + y, 3)
    if q is not None:
        print(q + 1, area(Shape.Rect(2.0, 5.0)))
";
        let ir = lower_src(src).unwrap();
        assert!(ir.contains("%ArchxEnum_Shape = type { i64, [2 x i64] }"), "{ir}");
        assert!(ir.contains("{ i1, i64 }"), "int | None must lower to stack {{ i1, i64 }}:\n{ir}");
        assert!(
            !ir.contains("%ArchxAny"),
            "static tuples, T | None, enums, and match must emit zero %ArchxAny overhead:\n{ir}"
        );
    }

    #[test]
    fn non_exhaustive_enum_match_and_oob_tuple_index_are_rejected() {
        let non_exh = "\
enum Cmd:
    Start(int)
    Stop

def run(c: Cmd) -> int:
    match c:
        case Cmd.Start(x):
            return x
    return 0

def main():
    print(run(Cmd.Stop))
";
        let err = lower_src(non_exh).unwrap_err();
        assert!(
            err.message.contains("non-exhaustive") && err.message.contains("Cmd.Stop"),
            "got: {}",
            err.message
        );

        let oob_tup = "\
def main():
    t = (1, \"hi\")
    print(t[2])
";
        let err2 = lower_src(oob_tup).unwrap_err();
        assert!(err2.message.contains("out of range"), "got: {}", err2.message);
    }

// ============================================================================
// AX-012: the emitted module must be a function of the source text alone
// ============================================================================

#[test]
fn monomorphized_definitions_have_canonical_order() {
    // Instances were previously collected in `HashMap`s and appended with `into_values()`, so the
    // order of `define` blocks — and therefore LLVM's symbol numbering and code layout — changed
    // between runs. Both dialects use `T`, so there are two instances to order.
    let src = "\
def ident[T](x: T) -> T:
    return x

def main():
    print(ident(1), ident(\"s\"))
";
    let toks = Lexer::new(src).tokenize().unwrap();
    let prog = Parser::new(toks, crate::dialect::Dialect::Native).parse_program().unwrap();
    let first = lower(&prog).unwrap();
    for _ in 0..8 {
        assert_eq!(lower(&prog).unwrap(), first, "lowering is not deterministic");
    }
    let int_pos = first.find("@archx_fn_4_test_8_ident__i").expect("int instance");
    let str_pos = first.find("@archx_fn_4_test_8_ident__s").expect("str instance");
    assert!(
        int_pos < str_pos,
        "instances must be emitted in sorted order (`ident__i` before `ident__s`)"
    );
}

#[test]
fn source_filename_names_the_module_and_escapes_safely() {
    let src = "func main():\n    print(1)\n";
    let toks = Lexer::new(src).tokenize().unwrap();
    let prog = Parser::new(toks, crate::dialect::Dialect::Native).parse_program().unwrap();
    let ir = lower_with_source(&prog, "demo", Some("demo.archx.lang"), SymbolVisibility::Default).unwrap();
    assert!(
        ir.contains("source_filename = \"demo.archx.lang\""),
        "the module should name its source: {ir}"
    );
    // A quote or backslash in a path must not break the IR literal.
    let escaped = lower_with_source(&prog, "odd", Some("odd\"name\\x.archx.lang"), SymbolVisibility::Default).unwrap();
    assert!(escaped.contains(r#"source_filename = "odd\22name\5Cx.archx.lang""#));
    // Omitting the name leaves the module unchanged, so `lower` keeps its old output.
    assert!(!lower(&prog).unwrap().contains("source_filename"));
}

// ============================================================================
// AX-094: escape-analysis-driven stack/region promotion
// ============================================================================

#[test]
fn ax094_stack_promotes_non_escaping_fixed_list() {
    let src = "\
func main():
    let xs = [1, 2, 3, 4]
    xs[1] += 5
    let total = 0
    for x in xs:
        total += x
    print(xs, len(xs), total)
";
    let ir = lower_src(src).unwrap();
    assert!(ir.contains("site=stack-promote"), "expected stack-promote proof:\n{ir}");
    assert!(ir.contains("alloca ["), "expected stack buffer alloca:\n{ir}");
    let main = ir.split("define private fastcc void @archx_region_release_from").next().unwrap_or(&ir);
    assert!(!main.contains("@malloc("), "stack-promoted list must not call malloc:\n{main}");
    assert!(!main.contains("@free("), "stack-promoted list must not call free:\n{main}");
}

#[test]
fn ax094_escaping_list_stays_on_heap() {
    let src = "\
struct Box:
    xs: [int]

func make() -> [int]:
    let xs = [1, 2, 3]
    return xs

func main():
    let ys = make()
    let box = Box(ys)
    print(box.xs[0], ys[1])
";
    let ir = lower_src(src).unwrap();
    assert!(
        !ir.contains("site=stack-promote") && !ir.contains("site=region-promote"),
        "escaping lists must not be stack/region promoted:\n{ir}"
    );
    assert!(ir.contains("@malloc("), "escaping list must keep its heap allocation:\n{ir}");
}

#[test]
fn ax094_region_promotes_dynamic_list_and_string_with_return_proof() {
    let src = "\
func work(n: int) -> int:
    let xs = [0; n]
    let label = \"packet_prefix_long_\" + str(n)
    let up = label.upper()
    return len(xs) + len(up)

func make(n: int) -> str:
    region:
        let body = \"region_body_payload_\" + str(n)
        return body + \"_tail_long_enough\"
    return \"\"

func main():
    print(work(10), len(make(9)))
";
    let ir = lower_src(src).unwrap();
    assert!(ir.contains("site=region-promote"), "expected region-promote proof:\n{ir}");
    assert!(ir.contains("site=return-promote"), "expected return-promote proof:\n{ir}");
    let work_start = ir.find("ax094_fn_8_test_4_work").or_else(|| ir.find("_4_work")).unwrap_or(0);
    let work = &ir[work_start..];
    let helper = work.find("define private").unwrap_or(work.len());
    let work_fn = &work[..helper];
    assert!(!work_fn.contains("@malloc("), "region-promoted initializer must not call malloc:\n{work_fn}");
}

#[test]
fn ax094_compat_loop_list_uses_stack_storage() {
    let src = "\
def main():
    total = 0
    for i in range(100):
        xs = [i, i + 1, i + 2]
        xs[1] += 5
        total += xs[0] + xs[1] + xs[2]
    print(total)
main()
";
    let ir = lower_src_dialect(src, crate::dialect::Dialect::Compat).unwrap();
    assert!(ir.contains("site=stack-promote"), "compat non-escaping loop list should use stack:\n{ir}");
    let user = ir.split("define private").next().unwrap_or(&ir);
    assert!(!user.contains("@malloc("), "compat stack-list path should not call malloc:\n{user}");
}
