//! AX-098: sanitizer and stack-hardening profile definitions.
//!
//! The definitions live in one place so the single-file driver (`--sanitizer`), the built-in
//! project profiles (`archx build --profile ubsan`, ...), the `archx sanitizer` introspection
//! subcommand and `ci/sanitizers.py` all agree on flags, runtime environment and target support.
//!
//! A note on LLVM IR input (which is all the Archx driver ever hands to clang):
//! * ASan, MSan, TSan and HWASan are LLVM IR passes, so clang instruments emitted IR directly.
//! * Clang's UBSan (`-fsanitize=undefined`), CFI type metadata, `safestack` and `shadowcallstack`
//!   checks are produced by Clang's C/C++ frontend, not by an IR pass on a `.ll` input. Passing
//!   those flags alone would silently do nothing. The Archx code generator therefore emits the
//!   UBSan checks, CFI type metadata/type tests and the function attributes itself (see
//!   `codegen::sanitize_ir` and `codegen::fn_values`).
//! * AArch64 Linux does not reserve x18 and compiler-rt ships no ShadowCallStack runtime, so the
//!   `shadow-call-stack` profile is instrumentation-only in the driver; the CI harness
//!   (`ci/sanitizers.py` plus `ci/scs_runtime.c`) supplies the x18 initializer and libc-call
//!   preservation wrappers when it actually links and runs a binary.

use crate::error_codes;
use crate::target::{Arch, Os, Target};
use crate::{DriverError, DriverResult};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sanitizer {
    Ubsan,
    Msan,
    Tsan,
    Hwasan,
    Cfi,
    SafeStack,
    ShadowCallStack,
}

/// The flag/runtime description of one sanitizer profile.
pub struct SanitizerSpec {
    pub name: &'static str,
    pub log_name: &'static str,
    pub description: &'static str,
    pub target: &'static str,
    pub opt_level: &'static str,
    pub compile_flags: &'static [&'static str],
    pub link_flags: &'static [&'static str],
    pub env: &'static [(&'static str, &'static str)],
    pub requires_lto: bool,
    pub requires_harness_runtime: bool,
}

impl Sanitizer {
    pub const ALL: [Sanitizer; 7] = [
        Sanitizer::Ubsan,
        Sanitizer::Msan,
        Sanitizer::Tsan,
        Sanitizer::Hwasan,
        Sanitizer::Cfi,
        Sanitizer::SafeStack,
        Sanitizer::ShadowCallStack,
    ];

    /// Canonical profile name; also the `--profile` name for project builds.
    pub fn name(self) -> &'static str {
        match self {
            Sanitizer::Ubsan => "ubsan",
            Sanitizer::Msan => "msan",
            Sanitizer::Tsan => "tsan",
            Sanitizer::Hwasan => "hwasan",
            Sanitizer::Cfi => "cfi",
            Sanitizer::SafeStack => "safe-stack",
            Sanitizer::ShadowCallStack => "shadow-call-stack",
        }
    }

    /// Accepts the canonical spelling and a couple of obvious aliases for `--sanitizer`.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "ubsan" | "undefined" => Some(Sanitizer::Ubsan),
            "msan" | "memory" => Some(Sanitizer::Msan),
            "tsan" | "thread" => Some(Sanitizer::Tsan),
            "hwasan" | "hwaddress" => Some(Sanitizer::Hwasan),
            "cfi" => Some(Sanitizer::Cfi),
            "safe-stack" | "safestack" => Some(Sanitizer::SafeStack),
            "shadow-call-stack" | "scs" => Some(Sanitizer::ShadowCallStack),
            _ => None,
        }
    }

    /// Canonical-only lookup used by the built-in project profiles (`--profile <name>`).
    pub fn parse_profile(text: &str) -> Option<Self> {
        Sanitizer::ALL.iter().copied().find(|s| s.name() == text)
    }

    pub fn is_profile_name(text: &str) -> bool {
        Sanitizer::parse_profile(text).is_some()
    }

    /// Static profile description (independent of the host; target validation is separate so
    /// `archx sanitizer flags <profile>` works on any development host).
    pub fn spec(self) -> SanitizerSpec {
        match self {
            Sanitizer::Ubsan => SanitizerSpec {
                name: "ubsan",
                log_name: "ubsan.log",
                description: "Archx IR UBSan checks: signed/unsigned overflow (nsw/nuw), div/rem \
                              by zero and INT_MIN/-1, shift counts, float-to-int casts (Clang's \
                              -fsanitize=undefined is frontend-only and a no-op on LLVM IR input)",
                target: "any",
                opt_level: "-O1",
                compile_flags: &["-fno-omit-frame-pointer", "-g"],
                link_flags: &[],
                env: &[],
                requires_lto: false,
                requires_harness_runtime: false,
            },
            Sanitizer::Msan => SanitizerSpec {
                name: "msan",
                log_name: "msan.log",
                description: "MemorySanitizer: uninitialized-memory reads, with origin tracking and PIE",
                target: "x86_64-linux",
                opt_level: "-O1",
                compile_flags: &[
                    "-fsanitize=memory",
                    "-fsanitize-memory-track-origins=2",
                    "-fno-omit-frame-pointer",
                    "-fno-optimize-sibling-calls",
                    "-fPIE",
                    "-g",
                ],
                link_flags: &["-fsanitize=memory", "-pie"],
                env: &[("MSAN_OPTIONS", "halt_on_error=1:exitcode=1")],
                requires_lto: false,
                requires_harness_runtime: false,
            },
            Sanitizer::Tsan => SanitizerSpec {
                name: "tsan",
                log_name: "tsan.log",
                description: "ThreadSanitizer: data races and synchronization misuse (PIE)",
                target: "linux",
                opt_level: "-O1",
                compile_flags: &[
                    "-fsanitize=thread",
                    "-fno-omit-frame-pointer",
                    "-fPIE",
                    "-g",
                ],
                link_flags: &["-fsanitize=thread", "-pie"],
                env: &[("TSAN_OPTIONS", "halt_on_error=1:exitcode=66")],
                requires_lto: false,
                requires_harness_runtime: false,
            },
            Sanitizer::Hwasan => SanitizerSpec {
                name: "hwasan",
                log_name: "hwasan.log",
                description: "Hardware-assisted AddressSanitizer using AArch64 top-byte-ignore \
                              (Linux AArch64, kernel 5.4+ tagged address ABI)",
                target: "aarch64-linux",
                opt_level: "-O1",
                compile_flags: &[
                    "-fsanitize=hwaddress",
                    // Pin the baseline ISA: clang's generic AArch64 enables FEAT_MTE, and
                    // HWASan then tags global addresses with SUBG/ADDG instructions. Those
                    // decode as UNDEF (SIGILL) on any CPU without MTE — proven by gdb in CI
                    // run 52924616961 (`.inst 0xb2e77fe0`, a SUBG, at a printf call site in
                    // 5 of 11 targets; same signature as google/sanitizers#1241 on Pi 4).
                    // armv8-a selects the MOVK-based tagged-globals sequence instead, so
                    // the same fully-instrumented binary runs on MTE and non-MTE hosts.
                    "-march=armv8-a",
                    // ...but -march alone does not stop clang 18's driver/HWASan pass from
                    // emitting SUBG for tagged globals on AArch64 (CI run 52928658039: same
                    // 0xb2e77fe0 SIGILL with the flag present). Disabling globals tagging
                    // removes the emission site; heap/stack instrumentation is unaffected.
                    // Trade-off recorded: HWASan stops checking tagged globals (AX-098).
                    "-mllvm",
                    "-hwasan-globals=0",
                    "-fno-omit-frame-pointer",
                    "-g",
                ],
                link_flags: &["-fsanitize=hwaddress"],
                env: &[("HWASAN_OPTIONS", "halt_on_error=1:exitcode=1")],
                requires_lto: false,
                requires_harness_runtime: false,
            },
            Sanitizer::Cfi => SanitizerSpec {
                name: "cfi",
                log_name: "cfi.log",
                description: "Control-flow integrity for Archx function values: LLVM !type metadata \
                              + llvm.type.test at every indirect call, lowered by LTO with hidden \
                              visibility (traps on signature mismatch)",
                target: "linux",
                opt_level: "-O1",
                compile_flags: &[
                    "-fsanitize=cfi-icall",
                    "-fvisibility=hidden",
                    "-fno-omit-frame-pointer",
                    "-g",
                ],
                link_flags: &["-fsanitize=cfi-icall"],
                env: &[],
                requires_lto: true,
                requires_harness_runtime: false,
            },
            Sanitizer::SafeStack => SanitizerSpec {
                name: "safe-stack",
                log_name: "safe_stack.log",
                description: "SafeStack: splits safe/unsafe stacks; Archx IR marks every function \
                              with the `safestack` attribute so LLVM's pass actually runs on IR",
                target: "linux",
                opt_level: "-O1",
                compile_flags: &[
                    "-fsanitize=safe-stack",
                    "-fno-omit-frame-pointer",
                    "-g",
                ],
                link_flags: &["-fsanitize=safe-stack"],
                env: &[],
                requires_lto: false,
                requires_harness_runtime: false,
            },
            Sanitizer::ShadowCallStack => SanitizerSpec {
                name: "shadow-call-stack",
                log_name: "shadow_call_stack.log",
                description: "ShadowCallStack (AArch64): return addresses on a shadow stack in x18; \
                              Archx IR marks every function `shadowcallstack`. Compiler-rt has no \
                              runtime and Linux does not reserve x18, so execution requires the \
                              ci/sanitizers.py harness runtime (x18 init + x18-preserving libc \
                              call wrappers)",
                target: "aarch64-linux",
                opt_level: "-O1",
                compile_flags: &[
                    "-fsanitize=shadow-call-stack",
                    "-ffixed-x18",
                    "-fno-omit-frame-pointer",
                    "-g",
                ],
                link_flags: &["-fsanitize=shadow-call-stack", "-ffixed-x18"],
                env: &[],
                requires_lto: false,
                requires_harness_runtime: true,
            },
        }
    }

    pub fn requires_lto(self) -> bool {
        self.spec().requires_lto
    }

    pub fn requires_harness_runtime(self) -> bool {
        self.spec().requires_harness_runtime
    }

    pub fn is_cfi(self) -> bool {
        self == Sanitizer::Cfi
    }

    /// Checks the requested Archx target against what this sanitizer/runtime supports.
    ///
    /// Target validation is explicit rather than left to the linker because several sanitizer
    /// flags are silently accepted or fail with an opaque runtime error on the wrong target.
    pub fn validate_target(self, target: Target) -> Result<(), String> {
        let supported = match self {
            Sanitizer::Ubsan => true,
            Sanitizer::Msan => target.os == Os::Linux && target.arch == Arch::X86_64,
            Sanitizer::Tsan | Sanitizer::Cfi | Sanitizer::SafeStack => target.os == Os::Linux,
            Sanitizer::Hwasan | Sanitizer::ShadowCallStack => {
                target.os == Os::Linux && target.arch == Arch::Aarch64
            }
        };
        if supported {
            return Ok(());
        }
        let why = match self {
            Sanitizer::Msan => {
                "MemorySanitizer's runtime is shipped and supported for x86_64 Linux in this matrix"
            }
            Sanitizer::Tsan => "ThreadSanitizer is supported on Linux ELF targets here",
            Sanitizer::Cfi => {
                "CFI needs ELF LTO with hidden visibility and lld (Linux x86_64/AArch64)"
            }
            Sanitizer::SafeStack => {
                "SafeStack's compiler-rt runtime is linked on Linux here (dynamic libraries are not supported by SafeStack)"
            }
            Sanitizer::Hwasan => {
                "HWASan uses AArch64 top-byte-ignore and requires Linux AArch64 (kernel 5.4+ tagged address ABI)"
            }
            Sanitizer::ShadowCallStack => {
                "ShadowCallStack is AArch64-only and its runtime/ABI support here targets AArch64 Linux"
            }
            Sanitizer::Ubsan => unreachable!(),
        };
        Err(format!(
            "sanitizer profile `{}` is not supported for target `{}`: {why}",
            self.name(),
            target.name()
        ))
    }
}

fn sanitizer_name_list() -> String {
    Sanitizer::ALL
        .iter()
        .map(|s| s.name())
        .collect::<Vec<_>>()
        .join(", ")
}

/// `archx sanitizer [list | flags <name> | <name>]`: introspection used by humans and by
/// `ci/sanitizers.py` so the harness never duplicates flag strings.
pub(crate) fn sanitizer_command(args: &[String]) -> DriverResult<i32> {
    let Some(command) = args.first().map(String::as_str) else {
        return Err(DriverError::new(
            error_codes::Code::MissingOptionValue,
            format!(
                "`archx sanitizer` needs a subcommand: `list` or `flags <name>` (profiles: {}); try `archx --help`",
                sanitizer_name_list()
            ),
        ));
    };
    match command {
        "-h" | "--help" | "help" => {
            println!("usage: archx sanitizer list");
            println!("       archx sanitizer flags <name>   (machine-readable profile flags)");
            println!("profiles: {}", sanitizer_name_list());
            Ok(0)
        }
        "list" => {
            if args.len() != 1 {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    "`archx sanitizer list` takes no further arguments",
                ));
            }
            println!("NAME                TARGET            DESCRIPTION");
            for sanitizer in Sanitizer::ALL {
                let spec = sanitizer.spec();
                println!(
                    "{:<19} {:<17} {}",
                    spec.name, spec.target, spec.description
                );
            }
            Ok(0)
        }
        "flags" => {
            let Some(value) = args.get(1) else {
                return Err(DriverError::new(
                    error_codes::Code::MissingOptionValue,
                    format!(
                        "`archx sanitizer flags` needs a profile name (profiles: {})",
                        sanitizer_name_list()
                    ),
                ));
            };
            if args.len() != 2 {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    "`archx sanitizer flags <name>` takes exactly one profile name",
                ));
            }
            print_sanitizer_flags(value)
        }
        profile if Sanitizer::parse(profile).is_some() => {
            if args.len() != 1 {
                return Err(DriverError::new(
                    error_codes::Code::UnknownOption,
                    "`archx sanitizer <name>` takes no further arguments (use `archx sanitizer flags <name>`)",
                ));
            }
            print_sanitizer_flags(profile)
        }
        other => Err(DriverError::new(
            error_codes::Code::UnknownOption,
            format!(
                "unknown sanitizer `{other}` (expected `list`, `flags <name>`, or one of: {})",
                sanitizer_name_list()
            ),
        )),
    }
}

fn print_sanitizer_flags(name: &str) -> DriverResult<i32> {
    let sanitizer = Sanitizer::parse(name).ok_or_else(|| {
        DriverError::new(
            error_codes::Code::UnknownOption,
            format!(
                "unknown sanitizer `{name}` (profiles: {})",
                sanitizer_name_list()
            ),
        )
    })?;
    let spec = sanitizer.spec();
    println!("profile: {}", spec.name);
    println!("log: {}", spec.log_name);
    println!("description: {}", spec.description);
    println!("opt: {}", spec.opt_level);
    println!("target: {}", spec.target);
    println!("compile: {}", spec.compile_flags.join(" "));
    println!("link: {}", spec.link_flags.join(" "));
    for (key, value) in spec.env {
        println!("env: {key}={value}");
    }
    println!("requires_lto: {}", spec.requires_lto);
    println!("requires_harness_runtime: {}", spec.requires_harness_runtime);
    Ok(0)
}

/// The single-file driver's target check plus the ShadowCallStack runtime guard.
pub(crate) fn validate_sanitizer_use(
    sanitizer: Sanitizer,
    target: Target,
    emit_ir: bool,
) -> DriverResult<()> {
    // `--emit-ir` only produces IR (the CFI metadata and stack attributes are target-independent
    // text); target/runtime restrictions apply when actually compiling and linking.
    if emit_ir {
        return Ok(());
    }
    sanitizer
        .validate_target(target)
        .map_err(|message| DriverError::new(error_codes::Code::UnknownOption, message))?;
    if sanitizer.requires_harness_runtime() {
        return Err(DriverError::new(
            error_codes::Code::UnknownOption,
            format!(
                "sanitizer profile `{}` needs a runtime that initializes x18 and preserves it \
                 across libc calls (compiler-rt ships none and Linux AArch64 does not reserve x18); \
                 run it through `python3 ci/sanitizers.py --profiles shadow-call-stack` or use \
                 `archx sanitizer flags shadow-call-stack` to build with ci/scs_runtime.c manually",
                sanitizer.name()
            ),
        ));
    }
    Ok(())
}

/// Converts a spec's flag slices into the owned `Vec<String>` shape `CompileOptions` uses.
pub(crate) fn flags(flags: &[&str]) -> Vec<String> {
    flags.iter().map(|flag| (*flag).to_string()).collect()
}
