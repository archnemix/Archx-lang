//! AX-045: deterministic static-archive staging for `.a`/`.lib` and `.axlib` outputs.
//!
//! The compiler has no external crates, so it delegates the archive container to the platform
//! `ar` (LLVM's `llvm-ar`, GNU/BSD `ar`, or `ARCHX_AR`). Members are staged under deterministic
//! names in a private temporary directory first, so the archive layout never depends on the
//! cache file names or on the temporary directory path. `rcsD` (zero timestamps) is attempted
//! first for reproducible archives and falls back to plain `rcs` on tools without `D`.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static ARCHIVE_SEQ: AtomicU64 = AtomicU64::new(0);

pub enum MemberSource {
    Path(PathBuf),
    Bytes(Vec<u8>),
}

pub struct ArchiveMember {
    pub name: String,
    pub source: MemberSource,
}

/// Finds an archive tool: `ARCHX_AR`, then `llvm-ar`, then `ar`, then LLVM's install directory
/// on Windows (which ships `llvm-ar.exe`).
pub fn find_ar() -> Option<PathBuf> {
    if let Ok(path) = env::var("ARCHX_AR") {
        if !path.is_empty() {
            return Some(PathBuf::from(path));
        }
    }
    for name in ["llvm-ar", "ar"] {
        if executable_exists(name) {
            return Some(PathBuf::from(name));
        }
    }
    if cfg!(windows) {
        for name in ["llvm-ar.exe", "ar.exe"] {
            let path = PathBuf::from(r"C:\Program Files\LLVM\bin").join(name);
            if path.is_file() {
                return Some(path);
            }
        }
    }
    None
}

fn executable_exists(name: &str) -> bool {
    // Spawning with `--version` may exit nonzero on tools that only implement the short flags;
    // any successful spawn proves the executable exists and is runnable.
    Command::new(name).arg("--version").output().is_ok()
}

/// Creates `output` as an ar archive containing `members` in the given order.
pub fn create_archive(output: &Path, members: &[ArchiveMember]) -> Result<(), String> {
    let ar = find_ar().ok_or_else(|| {
        "no `ar` archive tool found (searched `ARCHX_AR`, `llvm-ar`, `ar`, and C:\\Program Files\\LLVM\\bin); install LLVM/binutils or set `ARCHX_AR`".to_string()
    })?;
    let seq = ARCHIVE_SEQ.fetch_add(1, Ordering::Relaxed);
    let stage = env::temp_dir().join(format!("archx-ar-{}-{}", std::process::id(), seq));
    if stage.exists() {
        let _ = fs::remove_dir_all(&stage);
    }
    fs::create_dir_all(&stage)
        .map_err(|e| format!("cannot create archive staging dir `{}`: {e}", stage.display()))?;

    let mut names = Vec::with_capacity(members.len());
    for member in members {
        let dest = stage.join(&member.name);
        let result = match &member.source {
            MemberSource::Path(path) => fs::copy(path, &dest).map(|_| ()),
            MemberSource::Bytes(bytes) => fs::write(&dest, bytes),
        };
        if let Err(error) = result {
            let _ = fs::remove_dir_all(&stage);
            return Err(format!(
                "cannot stage archive member `{}` from `{}`: {error}",
                member.name,
                stage.display()
            ));
        }
        names.push(member.name.clone());
    }

    let abs_output = if output.is_absolute() {
        output.to_path_buf()
    } else {
        env::current_dir()
            .map_err(|e| format!("cannot resolve current directory: {e}"))?
            .join(output)
    };
    if abs_output.is_file() {
        fs::remove_file(&abs_output).map_err(|e| {
            let _ = fs::remove_dir_all(&stage);
            format!("cannot replace `{}`: {e}", abs_output.display())
        })?;
    }

    let run = |flag: &str| -> std::io::Result<std::process::Output> {
        let mut cmd = Command::new(&ar);
        cmd.current_dir(&stage).arg(flag).arg(&abs_output);
        for name in &names {
            cmd.arg(name);
        }
        cmd.output()
    };

    let first = run("rcsD");
    let outcome = match first {
        Ok(out) if out.status.success() => Ok(out),
        Ok(_) | Err(_) => {
            if abs_output.is_file() {
                let _ = fs::remove_file(&abs_output);
            }
            run("rcs")
        }
    };
    let _ = fs::remove_dir_all(&stage);
    let out = match outcome {
        Ok(out) => out,
        Err(error) => return Err(format!("failed to run `{}`: {error}", ar.display())),
    };
    if !out.status.success() {
        return Err(format!(
            "`{}` failed to create `{}`: {}",
            ar.display(),
            output.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}
