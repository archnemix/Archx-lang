//! Differential conformance harness (AX-007/AX-115): compile each probe with `archx`, run it
//! against the selected CPython interpreter on the same source bytes, and compare stdout
//! byte-for-byte. A probe may document a known gap with `# conformance: xfail [<code>] <reason>`
//! in its leading comment header; the code must equal the compiler diagnostic (E####) or
//! conformance code (C0001 stdout divergence, C0002 runtime failure) the probe actually produces.
//!
//! One run covers one Python interpreter (selected with `ARCHX_CONFORMANCE_PYTHON`, default
//! `python3`/`python`); it writes `tests/conformance/conformance.md` plus, when
//! `ARCHX_CONFORMANCE_RESULT` is set, a JSON artifact consumed by `tools/conformance_matrix.py`
//! to publish and gate the cross-version CPython 3.11/3.12/3.13 conformance percentage.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const TARGET_PASS_PERCENT: f64 = 95.0;
const ALLOWED_CONFORMANCE_CODES: [&str; 2] = ["C0001", "C0002"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Matched,
    Diverged,
    Xfail,
    Xpass,
    Invalid,
}

impl Status {
    fn as_str(self) -> &'static str {
        match self {
            Status::Matched => "matched",
            Status::Diverged => "diverged",
            Status::Xfail => "xfail",
            Status::Xpass => "xpass",
            Status::Invalid => "invalid",
        }
    }
}

struct ProbeResult {
    name: String,
    status: Status,
    code: Option<String>,
    reason: Option<String>,
    detail: Option<String>,
    reference_stdout: Option<String>,
    archx_stdout: Option<String>,
}

struct Report {
    results: Vec<ProbeResult>,
}

impl Report {
    fn count(&self, status: Status) -> usize {
        self.results.iter().filter(|r| r.status == status).count()
    }

    fn total(&self) -> usize {
        self.results.len()
    }
}

struct PythonInfo {
    executable: String,
    implementation: String,
    version: String,
    major_minor: String,
}

struct Marker {
    code: String,
    reason: String,
}

enum CompareKind {
    Match,
    Fail { code: String, detail: String },
    Invalid { detail: String },
}

struct Comparison {
    kind: CompareKind,
    reference_stdout: Option<String>,
    archx_stdout: Option<String>,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn archx_bin() -> PathBuf {
    // `CARGO_BIN_EXE_archx` is Cargo's own answer to "where is the binary this crate builds": it is
    // set for integration tests and works on every profile and every OS. ARCHX_BIN still overrides
    // it for a system install.
    if let Ok(path) = std::env::var("ARCHX_BIN") {
        return PathBuf::from(path);
    }
    PathBuf::from(env!("CARGO_BIN_EXE_archx"))
}

fn query_python(program: &str) -> Result<PythonInfo, String> {
    let probe = "import platform, sys; print(platform.python_implementation()); print('%d.%d.%d' % sys.version_info[:3])";
    let out = Command::new(program)
        .args(["-c", probe])
        .output()
        .map_err(|e| format!("cannot run `{program}`: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "`{program}` failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut lines = text.lines();
    let implementation = lines.next().unwrap_or("").trim().to_string();
    let version = lines.next().unwrap_or("").trim().to_string();
    let mut parts = version.split('.');
    let major = parts.next().unwrap_or("");
    let minor = parts.next().unwrap_or("");
    if major != "3" || minor.is_empty() || !minor.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!(
            "`{program}` reports unsupported version `{version}` (need Python 3)"
        ));
    }
    if implementation != "CPython" {
        return Err(format!(
            "conformance reference must be CPython, `{program}` is {implementation}"
        ));
    }
    Ok(PythonInfo {
        executable: program.to_string(),
        implementation,
        version: version.clone(),
        major_minor: format!("{major}.{minor}"),
    })
}

fn resolve_python() -> Result<PythonInfo, String> {
    let explicit = std::env::var("ARCHX_CONFORMANCE_PYTHON")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let info = if let Some(program) = explicit {
        query_python(&program)?
    } else {
        let mut last_error = String::new();
        let mut found = None;
        for program in ["python3", "python"] {
            match query_python(program) {
                Ok(info) => {
                    found = Some(info);
                    break;
                }
                Err(error) => last_error = error,
            }
        }
        found.ok_or_else(|| {
            format!(
                "no working CPython 3 interpreter (`python3` or `python`): {last_error}; \
                 set ARCHX_CONFORMANCE_PYTHON to select one explicitly"
            )
        })?
    };
    if let Ok(expected) = std::env::var("ARCHX_CONFORMANCE_EXPECT_PYTHON") {
        let expected = expected.trim();
        if !expected.is_empty()
            && info.version != expected
            && !info.version.starts_with(&format!("{expected}."))
        {
            return Err(format!(
                "expected CPython {expected}, but `{}` is {}",
                info.executable, info.version
            ));
        }
    }
    Ok(info)
}

fn resolve_clang() -> Result<(String, String), String> {
    let explicit = std::env::var("ARCHX_CC")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let candidates: Vec<String> = if let Some(program) = explicit {
        vec![program]
    } else {
        // Mirror `src/toolchain.rs::find_clang` so discovery does not disagree with the compiler.
        let mut list: Vec<String> = [
            "clang", "clang-21", "clang-20", "clang-19", "clang-18", "clang-17", "clang-16",
            "clang-15",
        ]
        .iter()
        .map(|name| name.to_string())
        .collect();
        if cfg!(windows) {
            let win_llvm = Path::new(r"C:\Program Files\LLVM\bin\clang.exe");
            if win_llvm.is_file() {
                list.push(win_llvm.to_string_lossy().into_owned());
            }
        }
        list
    };
    let mut last_error = String::new();
    for program in &candidates {
        match Command::new(program).arg("--version").output() {
            Ok(out) if out.status.success() => {
                let text = format!(
                    "{}{}",
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                );
                let version = text.lines().next().unwrap_or("").trim().to_string();
                if version.is_empty() {
                    last_error = format!("`{program} --version` printed nothing");
                    continue;
                }
                return Ok((program.clone(), version));
            }
            Ok(out) => {
                last_error = format!(
                    "`{program} --version` failed: {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                );
            }
            Err(error) => last_error = format!("cannot run `{program}`: {error}"),
        }
    }
    Err(format!(
        "no working clang found ({last_error}); install clang or set ARCHX_CC"
    ))
}

fn is_valid_failure_code(code: &str) -> bool {
    if ALLOWED_CONFORMANCE_CODES.contains(&code) {
        return true;
    }
    let bytes = code.as_bytes();
    bytes.len() == 5 && bytes[0] == b'E' && bytes[1..].iter().all(|byte| byte.is_ascii_digit())
}

fn parse_marker_comment(trimmed: &str, line_no: usize) -> Result<Marker, String> {
    let rest = trimmed
        .strip_prefix("# conformance:")
        .expect("prefix checked by caller")
        .trim_start();
    let rest = rest.strip_prefix("xfail").ok_or_else(|| {
        format!("unknown conformance directive on line {line_no}: `{trimmed}`")
    })?;
    if !rest.is_empty() && !rest.chars().next().is_some_and(char::is_whitespace) {
        return Err(format!(
            "xfail marker must be `# conformance: xfail [CODE] reason` (missing space after xfail) on line {line_no}: `{trimmed}`"
        ));
    }
    let rest = rest.trim_start();
    if !rest.starts_with('[') {
        return Err(format!(
            "xfail marker needs a `[CODE]` before the reason on line {line_no}: `{trimmed}`"
        ));
    }
    let Some(end) = rest.find(']') else {
        return Err(format!(
            "xfail marker has an unterminated `[CODE]` on line {line_no}: `{trimmed}`"
        ));
    };
    let code = &rest[1..end];
    if !is_valid_failure_code(code) {
        return Err(format!(
            "xfail marker code `{code}` must be a compiler code E#### or conformance code C0001/C0002 (line {line_no})"
        ));
    }
    let reason = rest[end + 1..].trim();
    if reason.is_empty() {
        return Err(format!(
            "xfail marker needs a reason after `{code}` on line {line_no}: `{trimmed}`"
        ));
    }
    Ok(Marker {
        code: code.to_string(),
        reason: reason.to_string(),
    })
}

/// AX-007 audit fix: the marker is looked up in the leading comment header rather than being tied
/// to line 2, so extra header comments/blank lines are allowed; still exactly one coded xfail
/// marker is accepted, it must carry a non-empty reason, and malformed/duplicate markers are
/// errors. Lines after the first non-comment line are program body and are never scanned.
fn parse_marker(source: &str) -> Result<Option<Marker>, String> {
    let mut lines = source.lines();
    let directive = lines.next().unwrap_or("");
    if directive.trim() != "# archx: dialect=compat, version=1" {
        return Err(format!(
            "line 1 must be `# archx: dialect=compat, version=1`, found `{directive}`"
        ));
    }
    let mut found: Option<Marker> = None;
    for (index, line) in source.lines().enumerate().skip(1) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !trimmed.starts_with('#') {
            break;
        }
        if !trimmed.starts_with("# conformance:") {
            continue;
        }
        let marker = parse_marker_comment(trimmed, index + 1)?;
        if found.is_some() {
            return Err(format!(
                "duplicate conformance marker on line {}",
                index + 1
            ));
        }
        found = Some(marker);
    }
    Ok(found)
}

fn normalise(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'\r' && index + 1 < bytes.len() && bytes[index + 1] == b'\n' {
            index += 1;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    out
}

fn text_of(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn diagnostic_code(stderr: &str) -> Option<String> {
    let bytes = stderr.as_bytes();
    let needle = b"error[";
    let mut start = 0;
    while let Some(offset) = find_bytes(&bytes[start..], needle) {
        let base = start + offset + needle.len();
        if base + 6 <= bytes.len()
            && bytes[base] == b'E'
            && bytes[base + 5] == b']'
            && bytes[base + 1..base + 5]
                .iter()
                .all(|byte| byte.is_ascii_digit())
        {
            return Some(String::from_utf8_lossy(&bytes[base..base + 5]).into_owned());
        }
        start = base;
    }
    None
}

fn invalid(detail: String) -> Comparison {
    Comparison {
        kind: CompareKind::Invalid { detail },
        reference_stdout: None,
        archx_stdout: None,
    }
}

fn compare(archx: &Path, probe: &Path, work: &Path, python: &PythonInfo, stem: &str) -> Comparison {
    let source = match fs::read(probe) {
        Ok(bytes) => bytes,
        Err(error) => return invalid(format!("cannot read probe: {error}")),
    };
    let py_name = format!("{stem}.py");
    let archx_name = format!("{stem}.archx.lang");
    let exe_name = if cfg!(windows) {
        format!("{stem}.exe")
    } else {
        stem.to_string()
    };
    if let Err(error) = fs::write(work.join(&py_name), &source) {
        return invalid(format!("cannot stage probe for CPython: {error}"));
    }
    if let Err(error) = fs::write(work.join(&archx_name), &source) {
        return invalid(format!("cannot stage probe for archx: {error}"));
    }

    // Pin encoding/hash/bytecode so the reference run is deterministic and host-independent.
    let python_run = Command::new(&python.executable)
        .arg(&py_name)
        .current_dir(work)
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
        .env("PYTHONHASHSEED", "0")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output();
    let python_run = match python_run {
        Ok(run) => run,
        Err(error) => {
            return invalid(format!(
                "cannot run CPython `{}`: {error}",
                python.executable
            ))
        }
    };
    if !python_run.status.success() {
        return Comparison {
            kind: CompareKind::Invalid {
                detail: format!(
                    "CPython {} failed (probe is not valid Python on this version): {}",
                    python.version,
                    String::from_utf8_lossy(&python_run.stderr).trim()
                ),
            },
            reference_stdout: None,
            archx_stdout: None,
        };
    }
    let want_bytes = normalise(&python_run.stdout);
    let reference_stdout = Some(text_of(&want_bytes));

    let build = Command::new(archx)
        .arg(&archx_name)
        .arg("-o")
        .arg(&exe_name)
        .current_dir(work)
        .output();
    let build = match build {
        Ok(output) => output,
        Err(error) => {
            return Comparison {
                kind: CompareKind::Invalid {
                    detail: format!("cannot run archx: {error}"),
                },
                reference_stdout,
                archx_stdout: None,
            }
        }
    };
    if !build.status.success() {
        let stderr = String::from_utf8_lossy(&build.stderr);
        let detail = format!("archx rejected the program: {}", stderr.trim());
        let kind = match diagnostic_code(&stderr) {
            Some(code) => CompareKind::Fail { code, detail },
            None => CompareKind::Invalid {
                detail: format!("archx failed without a diagnostic code: {}", stderr.trim()),
            },
        };
        return Comparison {
            kind,
            reference_stdout,
            archx_stdout: None,
        };
    }

    let run = Command::new(work.join(&exe_name))
        .current_dir(work)
        .output();
    let run = match run {
        Ok(output) => output,
        Err(error) => {
            return Comparison {
                kind: CompareKind::Invalid {
                    detail: format!("cannot run compiled probe: {error}"),
                },
                reference_stdout,
                archx_stdout: None,
            }
        }
    };
    let got_bytes = normalise(&run.stdout);
    let archx_stdout = Some(text_of(&got_bytes));
    if !run.status.success() {
        let detail = format!(
            "compiled program exited with {:?}: {}",
            run.status.code(),
            text_of(&got_bytes).trim()
        );
        return Comparison {
            kind: CompareKind::Fail {
                code: "C0002".to_string(),
                detail,
            },
            reference_stdout,
            archx_stdout,
        };
    }
    if want_bytes == got_bytes {
        Comparison {
            kind: CompareKind::Match,
            reference_stdout,
            archx_stdout,
        }
    } else {
        let detail = format!(
            "stdout differs\n--- CPython {} ---\n{}--- archx ---\n{}",
            python.version,
            reference_stdout.as_deref().unwrap_or(""),
            archx_stdout.as_deref().unwrap_or("")
        );
        Comparison {
            kind: CompareKind::Fail {
                code: "C0001".to_string(),
                detail,
            },
            reference_stdout,
            archx_stdout,
        }
    }
}

fn name_of(probe: &Path) -> String {
    probe
        .file_stem()
        .expect("probe path has a stem")
        .to_string_lossy()
        .to_string()
}

fn report_status(report: &Report) -> &'static str {
    if report.count(Status::Diverged) > 0
        || report.count(Status::Xpass) > 0
        || report.count(Status::Invalid) > 0
    {
        return "FAILED";
    }
    let total = report.total();
    let matched = report.count(Status::Matched);
    let strict = if total > 0 {
        100.0 * matched as f64 / total as f64
    } else {
        0.0
    };
    if strict + 1e-9 >= TARGET_PASS_PERCENT {
        "TARGET_MET"
    } else {
        "BELOW_TARGET"
    }
}

fn render_markdown(
    report: &Report,
    python: &PythonInfo,
    clang_program: &str,
    clang_version: &str,
) -> String {
    let total = report.total();
    let matched = report.count(Status::Matched);
    let diverged = report.count(Status::Diverged);
    let xfail = report.count(Status::Xfail);
    let xpass = report.count(Status::Xpass);
    let invalid = report.count(Status::Invalid);
    let reproducible = matched + diverged;
    let strict = if total > 0 {
        100.0 * matched as f64 / total as f64
    } else {
        0.0
    };
    let repro = if reproducible > 0 {
        100.0 * matched as f64 / reproducible as f64
    } else {
        0.0
    };
    let status = report_status(report);

    let mut out = String::new();
    out.push_str("# Conformance report\n\n");
    out.push_str(
        "<!-- Generated by `cargo test --test conformance` (AX-007/AX-115). Every probe in \
         `tests/conformance/` is one file that is legal Python and legal Archx; the same bytes are \
         run by CPython and compiled by `archx`, and stdout is compared byte-for-byte. Do not edit \
         by hand. -->\n\n",
    );
    let _ = writeln!(out, "* probes: {total}");
    let _ = writeln!(
        out,
        "* reference: {} {}",
        python.implementation, python.version
    );
    let _ = writeln!(out, "* clang: {clang_version} (`{clang_program}`)");
    let _ = writeln!(out, "* match CPython: {matched}");
    let _ = writeln!(out, "* diverged: {diverged}");
    let _ = writeln!(out, "* documented gaps (xfail): {xfail}");
    let _ = writeln!(out, "* unexpected passes (xpass): {xpass}");
    let _ = writeln!(out, "* invalid markers/probes: {invalid}");
    out.push_str("* skipped: 0\n\n");
    let _ = writeln!(
        out,
        "Strict pass rate (matched / all probes; xfail counts as not passing): **{strict:.1}%** \
         ({matched} of {total})."
    );
    if reproducible > 0 {
        let _ = writeln!(
            out,
            "Reproducible probes matching CPython (excluding documented gaps): **{repro:.1}%** \
             ({matched} of {reproducible})."
        );
    }
    let _ = writeln!(
        out,
        "Acceptance target: **{TARGET_PASS_PERCENT:.1}%** — status: **{status}**.\n"
    );

    let section = |status: Status| -> Vec<&ProbeResult> {
        report
            .results
            .iter()
            .filter(|result| result.status == status)
            .collect()
    };

    let diverged_rows = section(Status::Diverged);
    if !diverged_rows.is_empty() {
        out.push_str("## Diverged (must be fixed or marked xfail with a code)\n\n");
        for result in diverged_rows {
            let code = result.code.as_deref().unwrap_or("?");
            let detail = result.detail.as_deref().unwrap_or("");
            let _ = writeln!(
                out,
                "* `{}` [{code}]\n\n  ```\n  {}\n  ```\n",
                result.name,
                detail.replace('\n', "\n  ")
            );
        }
    }

    let xpass_rows = section(Status::Xpass);
    if !xpass_rows.is_empty() {
        out.push_str("## Unexpected passes (remove the `xfail` marker)\n\n");
        for result in xpass_rows {
            let code = result.code.as_deref().unwrap_or("?");
            let _ = writeln!(out, "* `{}` [{code}]", result.name);
        }
        out.push('\n');
    }

    let invalid_rows = section(Status::Invalid);
    if !invalid_rows.is_empty() {
        out.push_str("## Invalid markers or probe failures\n\n");
        for result in invalid_rows {
            let code = result.code.as_deref().unwrap_or("-");
            let detail = result.detail.as_deref().unwrap_or("");
            let _ = writeln!(
                out,
                "* `{}` [{code}] {}",
                result.name,
                detail.replace('\n', " ")
            );
        }
        out.push('\n');
    }

    let xfail_rows = section(Status::Xfail);
    if !xfail_rows.is_empty() {
        out.push_str("## Documented gaps\n\n");
        for result in xfail_rows {
            let code = result.code.as_deref().unwrap_or("?");
            let reason = result.reason.as_deref().unwrap_or("");
            let detail = result.detail.as_deref().unwrap_or("");
            let _ = writeln!(
                out,
                "* `{}` — [{code}] {reason} ({})",
                result.name,
                detail.replace('\n', " ")
            );
        }
        out.push('\n');
    }
    out
}

fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", ch as u32);
            }
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn json_opt(value: &Option<String>) -> String {
    match value {
        Some(text) => json_string(text),
        None => "null".to_string(),
    }
}

fn render_json(
    report: &Report,
    python: &PythonInfo,
    clang_program: &str,
    clang_version: &str,
) -> String {
    let total = report.total();
    let matched = report.count(Status::Matched);
    let diverged = report.count(Status::Diverged);
    let xfail = report.count(Status::Xfail);
    let xpass = report.count(Status::Xpass);
    let invalid = report.count(Status::Invalid);
    let strict = if total > 0 {
        100.0 * matched as f64 / total as f64
    } else {
        0.0
    };
    let reproducible = matched + diverged;
    let repro = if reproducible > 0 {
        100.0 * matched as f64 / reproducible as f64
    } else {
        0.0
    };
    let mut out = String::new();
    out.push_str("{\n");
    out.push_str("  \"schema\": 1,\n");
    out.push_str("  \"python\": {\n");
    let _ = writeln!(
        out,
        "    \"executable\": {},",
        json_string(&python.executable)
    );
    let _ = writeln!(
        out,
        "    \"implementation\": {},",
        json_string(&python.implementation)
    );
    let _ = writeln!(out, "    \"version\": {},", json_string(&python.version));
    let _ = writeln!(
        out,
        "    \"major_minor\": {}",
        json_string(&python.major_minor)
    );
    out.push_str("  },\n");
    out.push_str("  \"clang\": {\n");
    let _ = writeln!(out, "    \"program\": {},", json_string(clang_program));
    let _ = writeln!(out, "    \"version\": {}", json_string(clang_version));
    out.push_str("  },\n");
    let _ = writeln!(
        out,
        "  \"archx_version\": {},",
        json_string(env!("CARGO_PKG_VERSION"))
    );
    let _ = writeln!(out, "  \"target_percent\": {TARGET_PASS_PERCENT:.1},");
    let _ = writeln!(out, "  \"probes\": {total},");
    let _ = writeln!(out, "  \"matched\": {matched},");
    let _ = writeln!(out, "  \"diverged\": {diverged},");
    let _ = writeln!(out, "  \"xfail\": {xfail},");
    let _ = writeln!(out, "  \"xpass\": {xpass},");
    let _ = writeln!(out, "  \"invalid\": {invalid},");
    out.push_str("  \"skipped\": 0,\n");
    let _ = writeln!(out, "  \"pass_rate_percent\": {strict:.6},");
    let _ = writeln!(out, "  \"reproducible_percent\": {repro:.6},");
    let _ = writeln!(out, "  \"status\": {},", json_string(report_status(report)));
    out.push_str("  \"results\": [\n");
    for (index, result) in report.results.iter().enumerate() {
        let comma = if index + 1 == report.results.len() {
            ""
        } else {
            ","
        };
        out.push_str("    {\n");
        let _ = writeln!(out, "      \"name\": {},", json_string(&result.name));
        let _ = writeln!(
            out,
            "      \"status\": {},",
            json_string(result.status.as_str())
        );
        let _ = writeln!(out, "      \"code\": {},", json_opt(&result.code));
        let _ = writeln!(out, "      \"reason\": {},", json_opt(&result.reason));
        let _ = writeln!(out, "      \"detail\": {},", json_opt(&result.detail));
        let _ = writeln!(
            out,
            "      \"reference_stdout\": {},",
            json_opt(&result.reference_stdout)
        );
        let _ = writeln!(
            out,
            "      \"archx_stdout\": {}",
            json_opt(&result.archx_stdout)
        );
        let _ = writeln!(out, "    }}{comma}");
    }
    out.push_str("  ]\n}\n");
    out
}

fn publish(report: &Report, python: &PythonInfo, clang_program: &str, clang_version: &str) {
    let markdown = render_markdown(report, python, clang_program, clang_version);
    let path = root()
        .join("tests")
        .join("conformance")
        .join("conformance.md");
    fs::write(&path, markdown).unwrap_or_else(|error| {
        panic!("cannot write {}: {error}", path.display());
    });

    if let Ok(result_path) = std::env::var("ARCHX_CONFORMANCE_RESULT") {
        let result_path = result_path.trim();
        if !result_path.is_empty() {
            let path = PathBuf::from(result_path);
            if let Some(parent) = path.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent).unwrap_or_else(|error| {
                        panic!("cannot create {}: {error}", parent.display());
                    });
                }
            }
            let json = render_json(report, python, clang_program, clang_version);
            fs::write(&path, json).unwrap_or_else(|error| {
                panic!("cannot write {}: {error}", path.display());
            });
            eprintln!("conformance: wrote JSON result to {}", path.display());
        }
    }
}

#[test]
fn conformance_probes_match_cpython() {
    let archx = archx_bin();
    assert!(
        archx.is_file(),
        "no archx binary at {} — run `cargo build` first",
        archx.display()
    );
    let archx = fs::canonicalize(&archx).unwrap_or(archx);

    let probe_dir = root().join("tests").join("conformance");
    let mut probes: Vec<PathBuf> = fs::read_dir(&probe_dir)
        .expect("tests/conformance exists")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "py"))
        .collect();
    probes.sort();
    assert!(
        probes.len() >= 94,
        "the harness must cover at least the 94 audit probes, found {}",
        probes.len()
    );

    let python = resolve_python().unwrap_or_else(|error| panic!("conformance: {error}"));
    let (clang_program, clang_version) =
        resolve_clang().unwrap_or_else(|error| panic!("conformance: {error}"));

    let work = std::env::temp_dir().join(format!("archx-conformance-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).expect("create the work directory");

    let mut results = Vec::with_capacity(probes.len());
    for probe in &probes {
        let name = name_of(probe);
        let source = match fs::read_to_string(probe) {
            Ok(text) => text,
            Err(error) => {
                results.push(ProbeResult {
                    name,
                    status: Status::Invalid,
                    code: None,
                    reason: None,
                    detail: Some(format!("cannot read probe as UTF-8: {error}")),
                    reference_stdout: None,
                    archx_stdout: None,
                });
                continue;
            }
        };
        let stem = probe
            .file_stem()
            .expect("probe path has a stem")
            .to_string_lossy()
            .to_string();
        let marker = match parse_marker(&source) {
            Ok(marker) => marker,
            Err(detail) => {
                results.push(ProbeResult {
                    name,
                    status: Status::Invalid,
                    code: None,
                    reason: None,
                    detail: Some(detail),
                    reference_stdout: None,
                    archx_stdout: None,
                });
                continue;
            }
        };
        let comparison = compare(&archx, probe, &work, &python, &stem);
        let Comparison {
            kind,
            reference_stdout,
            archx_stdout,
        } = comparison;
        let (status, code, reason, detail) = match (kind, marker) {
            (CompareKind::Match, None) => (Status::Matched, None, None, None),
            (CompareKind::Match, Some(marker)) => (
                Status::Xpass,
                Some(marker.code),
                Some(marker.reason),
                Some("marked xfail but now matches CPython".to_string()),
            ),
            (CompareKind::Fail { code, detail }, None) => {
                (Status::Diverged, Some(code), None, Some(detail))
            }
            (CompareKind::Fail { code, detail }, Some(marker)) => {
                if marker.code == code {
                    (Status::Xfail, Some(code), Some(marker.reason), Some(detail))
                } else {
                    let detail = format!(
                        "xfail marker says [{}] but the failure is [{}]: {}",
                        marker.code, code, detail
                    );
                    (
                        Status::Invalid,
                        Some(code),
                        Some(marker.reason),
                        Some(detail),
                    )
                }
            }
            (CompareKind::Invalid { detail }, marker) => (
                Status::Invalid,
                None,
                marker.map(|marker| marker.reason),
                Some(detail),
            ),
        };
        results.push(ProbeResult {
            name,
            status,
            code,
            reason,
            detail,
            reference_stdout,
            archx_stdout,
        });
    }

    assert_eq!(
        results.len(),
        probes.len(),
        "every probe must produce a result (no silent skips)"
    );
    let report = Report { results };
    publish(&report, &python, &clang_program, &clang_version);
    let _ = fs::remove_dir_all(&work);

    let total = report.total();
    let matched = report.count(Status::Matched);
    let diverged = report.count(Status::Diverged);
    let xfail = report.count(Status::Xfail);
    let xpass = report.count(Status::Xpass);
    let invalid = report.count(Status::Invalid);
    let strict = if total > 0 {
        100.0 * matched as f64 / total as f64
    } else {
        0.0
    };
    let status = report_status(&report);
    eprintln!(
        "conformance: {matched}/{total} probes match CPython ({strict:.1}% strict, \
         target {TARGET_PASS_PERCENT:.1}% {status}); {xfail} documented gaps, {diverged} diverged, \
         {xpass} xpass, {invalid} invalid, 0 skipped; {} {}",
        python.implementation, python.version
    );

    let mut problems = Vec::new();
    if diverged > 0 {
        problems.push(format!("{diverged} undocumented divergence(s)"));
    }
    if xpass > 0 {
        problems.push(format!(
            "{xpass} probe(s) marked xfail now pass — remove the marker"
        ));
    }
    if invalid > 0 {
        problems.push(format!("{invalid} invalid marker(s)/probe failure(s)"));
    }
    let mut detail = String::new();
    for result in &report.results {
        match result.status {
            Status::Matched | Status::Xfail => {}
            Status::Diverged => {
                let _ = writeln!(
                    detail,
                    "  {} [{}]: {}",
                    result.name,
                    result.code.as_deref().unwrap_or("?"),
                    result.detail.as_deref().unwrap_or("")
                );
            }
            Status::Xpass => {
                let _ = writeln!(
                    detail,
                    "  {}: marked xfail but now matches CPython",
                    result.name
                );
            }
            Status::Invalid => {
                let _ = writeln!(
                    detail,
                    "  {} [{}]: {}",
                    result.name,
                    result.code.as_deref().unwrap_or("-"),
                    result.detail.as_deref().unwrap_or("")
                );
            }
        }
    }
    assert!(
        problems.is_empty(),
        "{}\nsee conformance.md for per-probe detail\n{detail}",
        problems.join(", ")
    );
}

#[test]
fn parse_marker_scans_leading_header_and_rejects_empty_or_duplicate_markers() {
    let ok = parse_marker(
        "# archx: dialect=compat, version=1\n# note\n\n# conformance: xfail [E0402] gap\nprint(1)\n",
    )
    .unwrap()
    .expect("marker in leading header");
    assert_eq!(ok.code, "E0402");
    assert_eq!(ok.reason, "gap");
    assert!(parse_marker(
        "# archx: dialect=compat, version=1\n# conformance: xfail [E0402]   \nprint(1)\n"
    )
    .is_err());
    assert!(parse_marker(
        "# archx: dialect=compat, version=1\n# conformance: xfail [E0402]\nprint(1)\n"
    )
    .is_err());
    assert!(parse_marker(
        "# archx: dialect=compat, version=1\n# conformance: xfail [E0402] a\n# conformance: xfail [E0402] b\n"
    )
    .is_err());
    assert!(parse_marker(
        "# archx: dialect=compat, version=1\nprint(1)\n# conformance: xfail [E0402] late\n"
    )
    .unwrap()
    .is_none());
}
