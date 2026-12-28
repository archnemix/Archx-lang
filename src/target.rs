//! AX-046: supported target architectures/OSes for cross-compilation.
//!
//! The user-facing spellings are the four targets the backlog names:
//! `x86_64-linux`, `aarch64-linux`, `x86_64-windows` and `arm64-macos`. Common full triples
//! (`x86_64-unknown-linux-gnu`, `aarch64-apple-darwin`, ...) are accepted as aliases.
//!
//! Target selection drives three things that used to be baked in with `cfg!(...)` at compiler
//! build time: the platform-specific runtime IR (`std.sys`/`std.fs`/`std.io`/`std.time`), the
//! C-ABI struct lowering in `codegen::ffi`, and the clang `--target`/artifact naming in the
//! driver. The compiler itself is still a native Rust binary; `Target::host()` is what an
//! unqualified `archx` invocation targets.

use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arch {
    X86_64,
    Aarch64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Os {
    Linux,
    Windows,
    Macos,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Target {
    pub arch: Arch,
    pub os: Os,
}

impl Default for Target {
    fn default() -> Self {
        Self::host()
    }
}

impl Target {
    pub const ALL: [Target; 4] = [
        Target {
            arch: Arch::X86_64,
            os: Os::Linux,
        },
        Target {
            arch: Arch::Aarch64,
            os: Os::Linux,
        },
        Target {
            arch: Arch::X86_64,
            os: Os::Windows,
        },
        Target {
            arch: Arch::Aarch64,
            os: Os::Macos,
        },
    ];

    /// The target the compiler binary itself runs on. Falls back to the nearest supported
    /// shape if the host is an architecture/OS pair outside the four cross targets.
    pub fn host() -> Self {
        let arch = match std::env::consts::ARCH {
            "aarch64" => Arch::Aarch64,
            _ => Arch::X86_64,
        };
        let os = match std::env::consts::OS {
            "windows" => Os::Windows,
            "macos" => Os::Macos,
            _ => Os::Linux,
        };
        Self { arch, os }
    }

    pub fn parse(text: &str) -> Option<Self> {
        let lowered = text.to_ascii_lowercase();
        match lowered.as_str() {
            "x86_64-linux" | "x86_64-unknown-linux-gnu" | "x86_64-linux-gnu" => Some(Target {
                arch: Arch::X86_64,
                os: Os::Linux,
            }),
            "aarch64-linux"
            | "aarch64-unknown-linux-gnu"
            | "aarch64-linux-gnu"
            | "arm64-linux" => Some(Target {
                arch: Arch::Aarch64,
                os: Os::Linux,
            }),
            "x86_64-windows"
            | "x86_64-pc-windows-msvc"
            | "x86_64-pc-windows-gnu"
            | "x86_64-w64-windows-gnu"
            | "x86_64-windows-gnu"
            | "x86_64-windows-msvc" => Some(Target {
                arch: Arch::X86_64,
                os: Os::Windows,
            }),
            "arm64-macos"
            | "aarch64-macos"
            | "aarch64-apple-darwin"
            | "arm64-apple-darwin"
            | "arm64-apple-macosx"
            | "aarch64-apple-macosx" => Some(Target {
                arch: Arch::Aarch64,
                os: Os::Macos,
            }),
            "x86_64-macos" | "x86_64-apple-darwin" => Some(Target {
                arch: Arch::X86_64,
                os: Os::Macos,
            }),
            _ => None,
        }
    }

    /// The canonical backlog spelling (`x86_64-linux`, `arm64-macos`, ...).
    pub fn name(self) -> &'static str {
        match (self.arch, self.os) {
            (Arch::X86_64, Os::Linux) => "x86_64-linux",
            (Arch::Aarch64, Os::Linux) => "aarch64-linux",
            (Arch::X86_64, Os::Windows) => "x86_64-windows",
            (Arch::Aarch64, Os::Macos) => "arm64-macos",
            (Arch::X86_64, Os::Macos) => "x86_64-macos",
            (Arch::Aarch64, Os::Windows) => "aarch64-windows",
        }
    }

    /// The clang `--target` triple used when cross-compiling (never passed when the target is
    /// the host, so a native clang/zig install keeps its default vendor/ABI).
    pub fn clang_triple(self) -> &'static str {
        match (self.arch, self.os) {
            (Arch::X86_64, Os::Linux) => "x86_64-linux-gnu",
            (Arch::Aarch64, Os::Linux) => "aarch64-linux-gnu",
            (Arch::X86_64, Os::Windows) => "x86_64-w64-windows-gnu",
            (Arch::Aarch64, Os::Windows) => "aarch64-w64-windows-gnu",
            (Arch::Aarch64, Os::Macos) => "aarch64-macos",
            (Arch::X86_64, Os::Macos) => "x86_64-macos",
        }
    }

    /// A short human description for `archx target list`.
    pub fn description(self) -> &'static str {
        match (self.arch, self.os) {
            (Arch::X86_64, Os::Linux) => "Linux x86-64 (ELF)",
            (Arch::Aarch64, Os::Linux) => "Linux ARM64 (ELF)",
            (Arch::X86_64, Os::Windows) => "Windows x86-64 (PE/COFF)",
            (Arch::Aarch64, Os::Macos) => "macOS Apple silicon (Mach-O)",
            (Arch::X86_64, Os::Macos) => "macOS Intel (Mach-O)",
            (Arch::Aarch64, Os::Windows) => "Windows ARM64 (PE/COFF)",
        }
    }

    pub fn is_windows(self) -> bool {
        self.os == Os::Windows
    }

    pub fn is_macos(self) -> bool {
        self.os == Os::Macos
    }

    pub fn platform_name(self) -> &'static str {
        match self.os {
            Os::Linux => "linux",
            Os::Windows => "windows",
            Os::Macos => "macos",
        }
    }
}

/// Parses `--target` from a value, with a compact diagnostic message.
pub fn parse_target(text: &str) -> Result<Target, String> {
    Target::parse(text).ok_or_else(|| {
        format!(
            "unknown target `{text}` (expected `x86_64-linux`, `aarch64-linux`, `x86_64-windows` or `arm64-macos`)"
        )
    })
}

/// Renders `archx target list`.
pub fn render_target_list() -> String {
    let host = Target::host();
    let mut out = String::from("supported targets (use with --target <name> or --target=<name>):\n");
    for target in Target::ALL {
        let mark = if target == host { " (host)" } else { "" };
        out.push_str(&format!(
            "  {:<16} {:<26} {}{}\n",
            target.name(),
            target.clang_triple(),
            target.description(),
            mark
        ));
    }
    out.push_str("\nsysroot: pass `--sysroot <dir>` (or `--sysroot=<dir>`) to clang for cross toolchains that need a target SDK/sysroot.\n");
    out.push_str("cross-compilation: clang must support the target triple or ARCHX_CC must point to a cross/zig driver (e.g. `zig cc` via a wrapper).\n");
    out
}

/// Returns the compiler flags selecting `target` and the optional sysroot. When `target` equals
/// the host target, no `--target` flag is added so the host clang's default vendor/CRT stays in
/// use (important on Windows where the host toolchain is typically MSVC rather than MinGW).
pub fn clang_target_args(target: Target, sysroot: Option<&PathBuf>) -> Vec<String> {
    let mut args = Vec::new();
    if target != Target::host() {
        args.push(format!("--target={}", target.clang_triple()));
    }
    if let Some(dir) = sysroot {
        args.push(format!("--sysroot={}", dir.display()));
    }
    args
}
