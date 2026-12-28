//! AX-043: the package manager — semver resolution, `archx.lock`, and `vendor/`.
//!
//! Archx has no crate dependencies by design, so this module is self-contained: a small SHA-256,
//! semver ordering and requirement matching, a local registry reader, a deterministic lockfile
//! writer/parser, and a vendoring tree-hash verifier.
//!
//! Registry layout: `<registry>/<name>/<version>/` contains the package's `archx.toml` (with
//! `[package] name`/`version`, optionally `[dependencies]`) plus its Archx sources. The registry
//! directory is resolved from `ARCHX_REGISTRY`, else `<project>/registry/`, else
//! `~/.archx/registry/`.
//!
//! Lockfile format (`archx.lock`): a small deterministic TOML-ish document of `[[package]]` blocks,
//! sorted by package name. Each block records `name`, `version`, `source`, `checksum` (SHA-256 of
//! the vendored tree) and `dependencies` (sorted direct dependency names). `archx build` never
//! consults the registry: it verifies the lockfile against `archx.toml` and each vendored tree
//! against its checksum, then hands the vendor directories to the module resolver as search roots.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::error_codes::Code;
use crate::{manifest, DriverError};

/// The lockfile written at the project root by `archx add` and verified by `archx build`.
pub const LOCK_FILE: &str = "archx.lock";
/// The directory vendored package trees live in, relative to the project root.
pub const VENDOR_DIR: &str = "vendor";

fn err(code: Code, message: impl Into<String>) -> DriverError {
    DriverError::new(code, message)
}

// ============================================================================
// SHA-256 (FIPS 180-4), hand-rolled so the compiler keeps zero crate dependencies.
// ============================================================================

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// Incremental SHA-256 hasher.
pub struct Sha256 {
    state: [u32; 8],
    buffer: [u8; 64],
    buffered: usize,
    length: u64,
}

impl Sha256 {
    pub fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            buffer: [0; 64],
            buffered: 0,
            length: 0,
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.length = self.length.wrapping_add(data.len() as u64);
        if self.buffered > 0 {
            let need = 64 - self.buffered;
            let take = need.min(data.len());
            self.buffer[self.buffered..self.buffered + take].copy_from_slice(&data[..take]);
            self.buffered += take;
            data = &data[take..];
            if self.buffered == 64 {
                let block = self.buffer;
                self.compress(&block);
                self.buffered = 0;
            }
        }
        while data.len() >= 64 {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[..64]);
            self.compress(&block);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buffer[..data.len()].copy_from_slice(data);
            self.buffered = data.len();
        }
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut a = self.state[0];
        let mut b = self.state[1];
        let mut c = self.state[2];
        let mut d = self.state[3];
        let mut e = self.state[4];
        let mut f = self.state[5];
        let mut g = self.state[6];
        let mut h = self.state[7];
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
        self.state[4] = self.state[4].wrapping_add(e);
        self.state[5] = self.state[5].wrapping_add(f);
        self.state[6] = self.state[6].wrapping_add(g);
        self.state[7] = self.state[7].wrapping_add(h);
    }

    pub fn finalize(mut self) -> [u8; 32] {
        let bit_len = self.length.wrapping_mul(8);
        self.update(&[0x80]);
        while self.buffered != 56 {
            self.update(&[0]);
        }
        // `update` above bumped `length` for padding; the length field uses the original bit count.
        self.buffer[56..64].copy_from_slice(&bit_len.to_be_bytes());
        let block = self.buffer;
        self.compress(&block);
        let mut out = [0u8; 32];
        for (i, word) in self.state.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }
}

#[cfg(test)]
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(data);
    h.finalize()
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

// ============================================================================
// Semver: `major.minor.patch[-prerelease]`, ordering, and requirement matching.
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Vec<String>,
}

impl Version {
    pub fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
            pre: Vec::new(),
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let core_pre = text.split('+').next().unwrap_or("");
        let (core, pre_text) = match core_pre.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (core_pre, None),
        };
        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 || parts.iter().any(|p| p.is_empty()) {
            return None;
        }
        let parse_num = |p: &str| -> Option<u64> {
            if !p.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            p.parse::<u64>().ok()
        };
        let major = parse_num(parts[0])?;
        let minor = parse_num(parts[1])?;
        let patch = parse_num(parts[2])?;
        let pre = parse_prerelease(pre_text)?;
        Some(Self {
            major,
            minor,
            patch,
            pre,
        })
    }
}

fn parse_prerelease(text: Option<&str>) -> Option<Vec<String>> {
    match text {
        None => Some(Vec::new()),
        Some("") => None,
        Some(text) => {
            let mut ids = Vec::new();
            for id in text.split('.') {
                if id.is_empty()
                    || !id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                {
                    return None;
                }
                ids.push(id.to_string());
            }
            Some(ids)
        }
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.pre.is_empty() {
            write!(f, "-{}", self.pre.join("."))?;
        }
        Ok(())
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        let base = (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch));
        if base != Ordering::Equal {
            return base;
        }
        // A version without a prerelease sorts after one with a prerelease of the same core.
        match (self.pre.is_empty(), other.pre.is_empty()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => {
                let n = self.pre.len().min(other.pre.len());
                for i in 0..n {
                    let ord = compare_pre_id(&self.pre[i], &other.pre[i]);
                    if ord != Ordering::Equal {
                        return ord;
                    }
                }
                self.pre.len().cmp(&other.pre.len())
            }
        }
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn compare_pre_id(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let an = a.bytes().all(|c| c.is_ascii_digit());
    let bn = b.bytes().all(|c| c.is_ascii_digit());
    match (an, bn) {
        (true, true) => {
            // Numeric identifiers compare numerically; compare by length then lexically to avoid
            // overflow on absurdly long registry version strings.
            let a = a.trim_start_matches('0');
            let b = b.trim_start_matches('0');
            a.len().cmp(&b.len()).then_with(|| a.cmp(b))
        }
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => a.cmp(b),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Op {
    Caret,
    Tilde,
    Exact,
    Ge,
    Gt,
    Le,
    Lt,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PartialVersion {
    major: u64,
    minor: Option<u64>,
    patch: Option<u64>,
    pre: Vec<String>,
}

fn parse_partial(text: &str, allow_pre: bool) -> Result<PartialVersion, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("empty version".to_string());
    }
    let core_pre = text.split('+').next().unwrap_or(text);
    let (core, pre_text) = match core_pre.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (core_pre, None),
    };
    let parts: Vec<&str> = core.split('.').collect();
    if parts.is_empty() || parts.len() > 3 || parts.iter().any(|p| p.is_empty()) {
        return Err(format!("`{text}` is not a version (expected major[.minor[.patch]])"));
    }
    let mut nums = Vec::new();
    for part in &parts {
        if !part.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("`{part}` in `{text}` is not a number"));
        }
        let n = part
            .parse::<u64>()
            .map_err(|_| format!("`{part}` in `{text}` is too large"))?;
        nums.push(n);
    }
    let pre = if pre_text.is_some() && !allow_pre {
        return Err(format!("prerelease tag in `{text}` is not allowed here"));
    } else {
        parse_prerelease(pre_text).ok_or_else(|| format!("invalid prerelease tag in `{text}`"))?
    };
    if !pre.is_empty() && nums.len() != 3 {
        return Err(format!("prerelease tag in `{text}` needs a full major.minor.patch version"));
    }
    Ok(PartialVersion {
        major: nums[0],
        minor: nums.get(1).copied(),
        patch: nums.get(2).copied(),
        pre,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Comparator {
    Caret(PartialVersion),
    Tilde(PartialVersion),
    Exact(PartialVersion),
    Ge(PartialVersion),
    Gt(PartialVersion),
    Le(PartialVersion),
    Lt(PartialVersion),
}

impl Comparator {
    fn lower(&self, p: &PartialVersion) -> Version {
        Version {
            major: p.major,
            minor: p.minor.unwrap_or(0),
            patch: p.patch.unwrap_or(0),
            pre: p.pre.clone(),
        }
    }

    fn matches(&self, v: &Version) -> bool {
        use std::cmp::Ordering;
        match self {
            Comparator::Caret(p) => {
                let lower = self.lower(p);
                if v.cmp(&lower) == Ordering::Less {
                    return false;
                }
                let upper = if p.major > 0 {
                    Version::new(p.major + 1, 0, 0)
                } else if let Some(minor) = p.minor {
                    if minor > 0 {
                        Version::new(0, minor + 1, 0)
                    } else if let Some(patch) = p.patch {
                        if patch > 0 {
                            Version::new(0, 0, patch + 1)
                        } else {
                            Version::new(0, 1, 0)
                        }
                    } else {
                        Version::new(0, 1, 0)
                    }
                } else {
                    Version::new(1, 0, 0)
                };
                v.cmp(&upper) == Ordering::Less
            }
            Comparator::Tilde(p) => {
                let lower = self.lower(p);
                if v.cmp(&lower) == Ordering::Less {
                    return false;
                }
                let upper = match p.minor {
                    Some(minor) => Version::new(p.major, minor + 1, 0),
                    None => Version::new(p.major + 1, 0, 0),
                };
                v.cmp(&upper) == Ordering::Less
            }
            Comparator::Exact(p) => {
                if p.patch.is_some() {
                    v.cmp(&self.lower(p)) == Ordering::Equal
                } else if let Some(minor) = p.minor {
                    v.cmp(&Version::new(p.major, minor, 0)) != Ordering::Less
                        && v.cmp(&Version::new(p.major, minor + 1, 0)) == Ordering::Less
                } else {
                    v.cmp(&Version::new(p.major, 0, 0)) != Ordering::Less
                        && v.cmp(&Version::new(p.major + 1, 0, 0)) == Ordering::Less
                }
            }
            Comparator::Ge(p) => v.cmp(&self.lower(p)) != Ordering::Less,
            Comparator::Gt(p) => v.cmp(&self.lower(p)) == Ordering::Greater,
            Comparator::Le(p) => v.cmp(&self.lower(p)) != Ordering::Greater,
            Comparator::Lt(p) => {
                if p.patch.is_some() {
                    v.cmp(&self.lower(p)) == Ordering::Less
                } else if let Some(minor) = p.minor {
                    v.cmp(&Version::new(p.major, minor, 0)) == Ordering::Less
                } else {
                    v.cmp(&Version::new(p.major, 0, 0)) == Ordering::Less
                }
            }
        }
    }
}

/// A semver requirement: `*`, `^1.2`, `~1.2.3`, `>=1.0`, exact `1.2.3`, and comma-separated
/// comparators (`>=1.0, <2.0`). Pre-release versions only match when the requirement names one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Requirement {
    comparators: Vec<Comparator>,
    allows_pre: bool,
    text: String,
}

impl Requirement {
    pub fn parse(text: &str) -> Result<Self, String> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err("empty requirement".to_string());
        }
        if trimmed == "*" {
            return Ok(Self {
                comparators: Vec::new(),
                allows_pre: false,
                text: trimmed.to_string(),
            });
        }
        let mut comparators = Vec::new();
        let mut allows_pre = false;
        for part in trimmed.split(',') {
            let part = part.trim();
            if part.is_empty() {
                return Err(format!("empty comparator in `{trimmed}`"));
            }
            let (op, rest) = if let Some(r) = part.strip_prefix(">=") {
                (Op::Ge, r)
            } else if let Some(r) = part.strip_prefix("<=") {
                (Op::Le, r)
            } else if let Some(r) = part.strip_prefix('>') {
                (Op::Gt, r)
            } else if let Some(r) = part.strip_prefix('<') {
                (Op::Lt, r)
            } else if let Some(r) = part.strip_prefix('^') {
                (Op::Caret, r)
            } else if let Some(r) = part.strip_prefix('~') {
                (Op::Tilde, r)
            } else if let Some(r) = part.strip_prefix('=') {
                (Op::Exact, r)
            } else {
                (Op::Exact, part)
            };
            let partial = parse_partial(rest.trim(), true)?;
            if !partial.pre.is_empty() {
                allows_pre = true;
            }
            let comparator = match op {
                Op::Caret => Comparator::Caret(partial),
                Op::Tilde => Comparator::Tilde(partial),
                Op::Exact => Comparator::Exact(partial),
                Op::Ge => Comparator::Ge(partial),
                Op::Gt => Comparator::Gt(partial),
                Op::Le => Comparator::Le(partial),
                Op::Lt => Comparator::Lt(partial),
            };
            comparators.push(comparator);
        }
        Ok(Self {
            comparators,
            allows_pre,
            text: trimmed.to_string(),
        })
    }

    pub fn matches(&self, version: &Version) -> bool {
        if !version.pre.is_empty() && !self.allows_pre {
            return false;
        }
        self.comparators.iter().all(|c| c.matches(version))
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }
}

// ============================================================================
// Registry lookup and dependency graph resolution.
// ============================================================================

/// Resolves the local registry directory: `ARCHX_REGISTRY`, else `<project>/registry/`, else
/// `~/.archx/registry/`. Returning a non-existent path is deliberate; the caller reports it.
pub fn registry_dir(project_root: &Path) -> PathBuf {
    if let Ok(dir) = std::env::var("ARCHX_REGISTRY") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    let local = project_root.join("registry");
    if local.is_dir() {
        return local;
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    if let Some(home) = home {
        return home.join(".archx").join("registry");
    }
    local
}

/// A package name is also a directory name under the registry and `vendor/`, so it is validated
/// with the same alphabet as the manifest's `package.name`.
pub fn validate_package_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name == "." || name == ".." {
        return Err(format!("invalid package name `{name}`"));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return Err(format!(
            "invalid package name `{name}` (use letters, digits, `.`, `_`, `-`)"
        ));
    }
    Ok(())
}

/// Every version directory under `<registry>/<name>/`, sorted ascending.
fn available_versions(registry: &Path, name: &str) -> Vec<Version> {
    let dir = registry.join(name);
    let Ok(read) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut versions: Vec<Version> = Vec::new();
    for entry in read.flatten() {
        if !entry.path().is_dir() {
            continue;
        }
        let text = entry.file_name().to_string_lossy().to_string();
        if let Some(v) = Version::parse(&text) {
            versions.push(v);
        }
    }
    versions.sort();
    versions.dedup();
    versions
}

fn package_manifest(
    registry: &Path,
    name: &str,
    version: &Version,
) -> Result<manifest::Manifest, DriverError> {
    let dir = registry.join(name).join(version.to_string());
    let path = dir.join(manifest::FILE_NAME);
    let text = fs::read_to_string(&path).map_err(|error| {
        err(
            Code::PackageNotFound,
            format!(
                "package `{name}` version `{version}` in registry `{}` has no readable `archx.toml`: {error}",
                registry.display()
            ),
        )
    })?;
    let parsed = manifest::load(&text, &dir).map_err(|diagnostic| {
        err(
            Code::PackageNotFound,
            format!(
                "package `{name}` version `{version}` has an invalid `archx.toml` at `{}`: {}",
                path.display(),
                diagnostic.message
            ),
        )
    })?;
    if parsed.name != name {
        return Err(err(
            Code::PackageNotFound,
            format!(
                "registry directory `{name}/{version}` contains a manifest named `{}` — the package name must match its directory",
                parsed.name
            ),
        ));
    }
    if parsed.version != version.to_string() {
        return Err(err(
            Code::PackageNotFound,
            format!(
                "registry directory `{name}/{version}` contains a manifest declaring version `{}` — it must match its directory",
                parsed.version
            ),
        ));
    }
    Ok(parsed)
}

/// One resolved package (name, exact version, sorted direct dependency names).
#[derive(Debug, Clone)]
pub struct ResolvedPackage {
    pub name: String,
    pub version: Version,
    pub dependencies: Vec<String>,
}

/// Resolves the full dependency graph for `root_deps` against `registry`. Picks the highest
/// version satisfying every requirement on a package, rejects unsatisfiable requirements
/// (`E0211`) and dependency cycles (`E0212`), and returns the packages sorted by name.
pub fn resolve_graph(
    registry: &Path,
    root_deps: &BTreeMap<String, String>,
) -> Result<Vec<ResolvedPackage>, DriverError> {
    let mut parsed_roots: BTreeMap<String, Requirement> = BTreeMap::new();
    for (name, text) in root_deps {
        validate_package_name(name)
            .map_err(|msg| err(Code::InvalidRequirement, format!("`[dependencies]`: {msg}")))?;
        let req = Requirement::parse(text).map_err(|msg| {
            err(
                Code::InvalidRequirement,
                format!("invalid requirement `{text}` for dependency `{name}` in archx.toml: {msg}"),
            )
        })?;
        parsed_roots.insert(name.clone(), req);
    }

    let mut selected: BTreeMap<String, Version> = BTreeMap::new();
    let mut edges: BTreeMap<String, BTreeMap<String, Requirement>> = BTreeMap::new();

    for _round in 0..256 {
        // Gather every active constraint on every package, with who asked for it.
        let mut constraints: BTreeMap<String, Vec<(String, Requirement)>> = BTreeMap::new();
        for (name, req) in &parsed_roots {
            constraints
                .entry(name.clone())
                .or_default()
                .push(("the project manifest".to_string(), req.clone()));
        }
        for (pkg, deps) in &edges {
            if !selected.contains_key(pkg) {
                continue;
            }
            for (dep, req) in deps {
                constraints
                    .entry(dep.clone())
                    .or_default()
                    .push((format!("package `{pkg}`"), req.clone()));
            }
        }

        let mut next_selected: BTreeMap<String, Version> = BTreeMap::new();
        for (name, reqs) in &constraints {
            let versions = available_versions(registry, name);
            if versions.is_empty() {
                return Err(err(
                    Code::PackageNotFound,
                    format!(
                        "package `{name}` was not found in registry `{}` (expected a version directory under `{}`)",
                        registry.display(),
                        registry.join(name).display()
                    ),
                ));
            }
            let matched: Vec<&Version> = versions
                .iter()
                .filter(|v| reqs.iter().all(|(_, r)| r.matches(v)))
                .collect();
            let Some(chosen) = matched.last() else {
                let available: Vec<String> = versions.iter().map(|v| v.to_string()).collect();
                let wanted: Vec<String> = reqs
                    .iter()
                    .map(|(who, r)| format!("`{}` requires `{name}` `{}`", who, r.as_str()))
                    .collect();
                return Err(err(
                    Code::PackageConflict,
                    format!(
                        "version conflict for package `{name}`: {}; available versions in `{}`: {}",
                        wanted.join("; "),
                        registry.display(),
                        available.join(", ")
                    ),
                ));
            };
            next_selected.insert(name.clone(), (*chosen).clone());
        }

        let mut next_edges: BTreeMap<String, BTreeMap<String, Requirement>> = BTreeMap::new();
        for (name, version) in &next_selected {
            let unchanged = selected.get(name) == Some(version);
            if unchanged {
                if let Some(existing) = edges.get(name) {
                    next_edges.insert(name.clone(), existing.clone());
                    continue;
                }
            }
            let pkg = package_manifest(registry, name, version)?;
            let mut dep_reqs = BTreeMap::new();
            for (dep_name, req_text) in &pkg.dependencies {
                validate_package_name(dep_name).map_err(|msg| {
                    err(
                        Code::InvalidRequirement,
                        format!("package `{name}` {version} declares {msg}"),
                    )
                })?;
                let req = Requirement::parse(req_text).map_err(|msg| {
                    err(
                        Code::InvalidRequirement,
                        format!(
                            "package `{name}` {version} declares dependency `{dep_name}` with an invalid requirement `{req_text}`: {msg}"
                        ),
                    )
                })?;
                dep_reqs.insert(dep_name.clone(), req);
            }
            next_edges.insert(name.clone(), dep_reqs);
        }

        let changed = next_selected != selected || next_edges != edges;
        selected = next_selected;
        edges = next_edges;
        if !changed {
            break;
        }
    }

    // Cycle detection over the selected dependency graph (A -> B -> A is rejected).
    let graph: BTreeMap<String, Vec<String>> = edges
        .iter()
        .map(|(name, deps)| (name.clone(), deps.keys().cloned().collect()))
        .collect();
    let mut state: BTreeMap<String, u8> = BTreeMap::new();
    let mut stack: Vec<String> = Vec::new();
    for name in graph.keys() {
        if let Some(cycle) = find_cycle(name, &graph, &mut state, &mut stack) {
            let chain: Vec<String> = cycle.iter().map(|n| format!("`{n}`")).collect();
            return Err(err(
                Code::PackageCycle,
                format!(
                    "package dependency cycle: {} — packages cannot depend on themselves, even transitively",
                    chain.join(" -> ")
                ),
            ));
        }
    }

    let resolved = selected
        .into_iter()
        .map(|(name, version)| {
            let dependencies = edges
                .get(&name)
                .map(|deps| deps.keys().cloned().collect())
                .unwrap_or_default();
            ResolvedPackage {
                name,
                version,
                dependencies,
            }
        })
        .collect();
    Ok(resolved)
}

fn find_cycle(
    node: &str,
    graph: &BTreeMap<String, Vec<String>>,
    state: &mut BTreeMap<String, u8>,
    stack: &mut Vec<String>,
) -> Option<Vec<String>> {
    match state.get(node).copied().unwrap_or(0) {
        1 => {
            let start = stack.iter().position(|n| n == node).unwrap_or(0);
            let mut cycle: Vec<String> = stack[start..].to_vec();
            cycle.push(node.to_string());
            return Some(cycle);
        }
        2 => return None,
        _ => {}
    }
    state.insert(node.to_string(), 1);
    stack.push(node.to_string());
    if let Some(children) = graph.get(node) {
        for child in children {
            if let Some(cycle) = find_cycle(child, graph, state, stack) {
                return Some(cycle);
            }
        }
    }
    stack.pop();
    state.insert(node.to_string(), 2);
    None
}

// ============================================================================
// Vendoring and deterministic tree hashing.
// ============================================================================

fn copy_tree(src: &Path, dst: &Path) -> Result<(), DriverError> {
    fs::create_dir_all(dst).map_err(|error| {
        err(
            Code::TemporaryFileFailed,
            format!("cannot create `{}`: {error}", dst.display()),
        )
    })?;
    let entries = fs::read_dir(src).map_err(|error| {
        err(
            Code::PackageNotFound,
            format!("cannot read package directory `{}`: {error}", src.display()),
        )
    })?;
    let mut children: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    children.sort();
    for child in children {
        let name = child.file_name().unwrap_or_default();
        let target = dst.join(name);
        if child.is_dir() {
            copy_tree(&child, &target)?;
        } else if child.is_file() {
            fs::copy(&child, &target).map_err(|error| {
                err(
                    Code::TemporaryFileFailed,
                    format!(
                        "cannot copy `{}` to `{}`: {error}",
                        child.display(),
                        target.display()
                    ),
                )
            })?;
        }
    }
    Ok(())
}

/// Hashes a directory tree deterministically: relative paths sorted, each contributing its path
/// bytes, a NUL separator, the little-endian length of its contents, and the contents themselves.
pub fn tree_hash(dir: &Path) -> Result<[u8; 32], DriverError> {
    fn collect(dir: &Path, base: &Path, files: &mut Vec<(String, PathBuf)>) -> Result<(), DriverError> {
        let entries = fs::read_dir(dir).map_err(|error| {
            err(
                Code::VendorChecksumMismatch,
                format!("cannot read vendored directory `{}`: {error}", dir.display()),
            )
        })?;
        for entry in entries {
            let entry = entry.map_err(|error| {
                err(
                    Code::VendorChecksumMismatch,
                    format!("cannot read an entry in `{}`: {error}", dir.display()),
                )
            })?;
            let path = entry.path();
            if path.is_dir() {
                collect(&path, base, files)?;
            } else if path.is_file() {
                let rel = path
                    .strip_prefix(base)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                files.push((rel, path));
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    collect(dir, dir, &mut files)?;
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let mut hasher = Sha256::new();
    for (rel, path) in files {
        let bytes = fs::read(&path).map_err(|error| {
            err(
                Code::VendorChecksumMismatch,
                format!("cannot read vendored file `{}`: {error}", path.display()),
            )
        })?;
        hasher.update(rel.as_bytes());
        hasher.update(&[0]);
        hasher.update(&(bytes.len() as u64).to_le_bytes());
        hasher.update(&bytes);
    }
    Ok(hasher.finalize())
}

/// Copies every resolved package into `<root>/vendor/<name>/<version>/`, replacing any previous
/// vendor tree, and returns the lock entries with the SHA-256 of each vendored tree.
pub fn vendor_packages(
    root: &Path,
    registry: &Path,
    resolved: &[ResolvedPackage],
) -> Result<Vec<LockedPackage>, DriverError> {
    let vendor_root = root.join(VENDOR_DIR);
    if vendor_root.exists() {
        fs::remove_dir_all(&vendor_root).map_err(|error| {
            err(
                Code::TemporaryFileFailed,
                format!("cannot replace `{}`: {error}", vendor_root.display()),
            )
        })?;
    }
    let mut locked = Vec::with_capacity(resolved.len());
    for pkg in resolved {
        let version_text = pkg.version.to_string();
        let src = registry.join(&pkg.name).join(&version_text);
        if !src.is_dir() {
            return Err(err(
                Code::PackageNotFound,
                format!(
                    "package `{}` version `{version_text}` is missing from registry `{}`",
                    pkg.name,
                    registry.display()
                ),
            ));
        }
        let dst = vendor_root.join(&pkg.name).join(&version_text);
        copy_tree(&src, &dst)?;
        let checksum = hex(&tree_hash(&dst)?);
        locked.push(LockedPackage {
            name: pkg.name.clone(),
            version: pkg.version.clone(),
            source: "registry".to_string(),
            checksum,
            dependencies: pkg.dependencies.clone(),
        });
    }
    locked.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(locked)
}

// ============================================================================
// `archx.lock` rendering and parsing.
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockedPackage {
    pub name: String,
    pub version: Version,
    pub source: String,
    pub checksum: String,
    pub dependencies: Vec<String>,
}

/// Renders the lockfile deterministically: packages sorted by name, dependencies sorted.
pub fn render_lock(packages: &[LockedPackage]) -> String {
    let mut sorted: Vec<&LockedPackage> = packages.iter().collect();
    sorted.sort_by(|a, b| a.name.cmp(&b.name));
    let mut out = String::new();
    out.push_str("# archx.lock — generated by `archx add`; commit this file and do not edit it by hand.\n");
    out.push_str("version = 1\n");
    for pkg in sorted {
        out.push_str("\n[[package]]\n");
        out.push_str(&format!("name = \"{}\"\n", pkg.name));
        out.push_str(&format!("version = \"{}\"\n", pkg.version));
        out.push_str(&format!("source = \"{}\"\n", pkg.source));
        out.push_str(&format!("checksum = \"{}\"\n", pkg.checksum));
        let mut deps = pkg.dependencies.clone();
        deps.sort();
        let rendered: Vec<String> = deps.iter().map(|d| format!("\"{d}\"")).collect();
        out.push_str(&format!("dependencies = [{}]\n", rendered.join(", ")));
    }
    out
}

fn parse_quoted(value: &str) -> Result<String, String> {
    let value = value.trim();
    if !value.starts_with('"') || !value.ends_with('"') || value.len() < 2 {
        return Err(format!("expected a quoted string, found `{value}`"));
    }
    let inner = &value[1..value.len() - 1];
    let mut out = String::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => return Err(format!("unsupported escape `\\{other}`")),
                None => return Err("dangling escape".to_string()),
            }
        } else {
            out.push(c);
        }
    }
    Ok(out)
}

fn parse_string_array(value: &str) -> Result<Vec<String>, String> {
    let value = value.trim();
    if !value.starts_with('[') || !value.ends_with(']') {
        return Err(format!("expected an array of strings, found `{value}`"));
    }
    let inner = &value[1..value.len() - 1];
    let mut out = Vec::new();
    let bytes = inner.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        if bytes[i] != b'"' {
            return Err(format!("expected a quoted string in `{value}`"));
        }
        let start = i;
        i += 1;
        while i < bytes.len() {
            if bytes[i] == b'\\' {
                i += 2;
                continue;
            }
            if bytes[i] == b'"' {
                i += 1;
                break;
            }
            i += 1;
        }
        if i > bytes.len() || bytes.get(i - 1) != Some(&b'"') {
            return Err(format!("unterminated string in `{value}`"));
        }
        out.push(parse_quoted(&inner[start..i])?);
    }
    Ok(out)
}

/// Parses `archx.lock`; malformed content is `E0213` (lockfile mismatch/malformed).
pub fn parse_lock(text: &str) -> Result<Vec<LockedPackage>, DriverError> {
    let malformed = |line: usize, message: String| {
        err(
            Code::LockfileMismatch,
            format!("malformed `{LOCK_FILE}` at line {line}: {message}"),
        )
    };
    #[derive(Default)]
    struct Builder {
        name: Option<String>,
        version: Option<Version>,
        source: Option<String>,
        checksum: Option<String>,
        dependencies: Option<Vec<String>>,
    }
    let mut version_seen = false;
    let mut builders: Vec<Builder> = Vec::new();
    let mut current: Option<Builder> = None;
    let finish = |b: Builder, count: usize| -> Result<LockedPackage, DriverError> {
        let name = b.name.ok_or_else(|| {
            err(
                Code::LockfileMismatch,
                format!("`{LOCK_FILE}`: [[package]] block {} has no `name`", count + 1),
            )
        })?;
        let version = b.version.ok_or_else(|| {
            err(
                Code::LockfileMismatch,
                format!("`{LOCK_FILE}`: package `{name}` has no `version`"),
            )
        })?;
        let source = b.source.ok_or_else(|| {
            err(
                Code::LockfileMismatch,
                format!("`{LOCK_FILE}`: package `{name}` has no `source`"),
            )
        })?;
        let checksum = b.checksum.ok_or_else(|| {
            err(
                Code::LockfileMismatch,
                format!("`{LOCK_FILE}`: package `{name}` has no `checksum`"),
            )
        })?;
        let dependencies = b.dependencies.unwrap_or_default();
        Ok(LockedPackage {
            name,
            version,
            source,
            checksum,
            dependencies,
        })
    };

    for (index, raw) in text.lines().enumerate() {
        let line_no = index + 1;
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line == "[[package]]" {
            if let Some(b) = current.take() {
                builders.push(b);
            }
            current = Some(Builder::default());
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(malformed(line_no, format!("expected `key = value`, found `{line}`")));
        };
        let key = key.trim();
        let value = value.trim();
        match &mut current {
            None => {
                if key == "version" {
                    if value != "1" {
                        return Err(malformed(
                            line_no,
                            format!("unsupported lockfile version `{value}` (expected 1)"),
                        ));
                    }
                    version_seen = true;
                } else {
                    return Err(malformed(
                        line_no,
                        format!("unknown top-level key `{key}` (expected `version = 1`)"),
                    ));
                }
            }
            Some(b) => match key {
                "name" => {
                    let name = parse_quoted(value).map_err(|m| malformed(line_no, m))?;
                    validate_package_name(&name).map_err(|m| malformed(line_no, m))?;
                    b.name = Some(name);
                }
                "version" => {
                    let text = parse_quoted(value).map_err(|m| malformed(line_no, m))?;
                    let version = Version::parse(&text)
                        .ok_or_else(|| malformed(line_no, format!("invalid version `{text}`")))?;
                    b.version = Some(version);
                }
                "source" => b.source = Some(parse_quoted(value).map_err(|m| malformed(line_no, m))?),
                "checksum" => {
                    b.checksum = Some(parse_quoted(value).map_err(|m| malformed(line_no, m))?)
                }
                "dependencies" => {
                    b.dependencies = Some(parse_string_array(value).map_err(|m| malformed(line_no, m))?)
                }
                other => {
                    return Err(malformed(line_no, format!("unknown key `{other}` in [[package]]")));
                }
            },
        }
    }
    if let Some(b) = current.take() {
        builders.push(b);
    }
    if !version_seen && !builders.is_empty() {
        return Err(err(
            Code::LockfileMismatch,
            format!("malformed `{LOCK_FILE}`: missing `version = 1` header"),
        ));
    }
    let mut packages = Vec::with_capacity(builders.len());
    for (i, b) in builders.into_iter().enumerate() {
        packages.push(finish(b, i)?);
    }
    let mut seen = BTreeSet::new();
    for pkg in &packages {
        if !seen.insert(pkg.name.clone()) {
            return Err(err(
                Code::LockfileMismatch,
                format!(
                    "`{LOCK_FILE}` lists package `{}` more than once (one version per package)",
                    pkg.name
                ),
            ));
        }
    }
    packages.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(packages)
}

// ============================================================================
// `archx build`: lockfile verification and vendor search roots.
// ============================================================================

/// Validates the lockfile against the manifest, verifies every vendored tree hash, and returns
/// the module-search roots for the vendored packages. Never touches the registry, so `--offline`
/// builds work on a machine that has only `archx.toml`, sources, `archx.lock`, and `vendor/`.
pub fn prepare_build(
    root: &Path,
    dependencies: &BTreeMap<String, String>,
    offline: bool,
) -> Result<Vec<PathBuf>, DriverError> {
    let lock_path = root.join(LOCK_FILE);
    if !lock_path.is_file() {
        if !dependencies.is_empty() {
            let names: Vec<String> = dependencies
                .iter()
                .map(|(n, r)| format!("`{n} = \"{r}\"`"))
                .collect();
            let offline_note = if offline { " (offline build)" } else { "" };
            return Err(err(
                Code::LockfileMismatch,
                format!(
                    "`archx.toml` lists dependencies {} but `{LOCK_FILE}` is missing{offline_note} — run `archx add <name>@<requirement>` to resolve and vendor them",
                    names.join(", ")
                ),
            ));
        }
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(&lock_path).map_err(|error| {
        err(
            Code::LockfileMismatch,
            format!("cannot read `{}`: {error}", lock_path.display()),
        )
    })?;
    let locked = parse_lock(&text)?;

    // The manifest's dependency set must agree with the lockfile: every root requirement has a
    // locked package satisfying it, every dependency edge resolves, and no lock package is extra.
    let mut by_name: BTreeMap<&str, &LockedPackage> = BTreeMap::new();
    for pkg in &locked {
        if pkg.source != "registry" {
            return Err(err(
                Code::LockfileMismatch,
                format!(
                    "`{LOCK_FILE}` package `{}` has unsupported source `{}` (expected `registry`)",
                    pkg.name, pkg.source
                ),
            ));
        }
        by_name.insert(pkg.name.as_str(), pkg);
    }

    let mut roots: BTreeMap<String, Requirement> = BTreeMap::new();
    for (name, req_text) in dependencies {
        let req = Requirement::parse(req_text).map_err(|msg| {
            err(
                Code::InvalidRequirement,
                format!("invalid requirement `{req_text}` for dependency `{name}` in archx.toml: {msg}"),
            )
        })?;
        let Some(pkg) = by_name.get(name.as_str()) else {
            return Err(err(
                Code::LockfileMismatch,
                format!(
                    "`archx.toml` requires `{name}` `{req_text}` but `{LOCK_FILE}` has no package `{name}` — run `archx add {name}@{req_text}` to refresh the lockfile"
                ),
            ));
        };
        if !req.matches(&pkg.version) {
            return Err(err(
                Code::LockfileMismatch,
                format!(
                    "`archx.toml` requires `{name}` `{req_text}` but `{LOCK_FILE}` pins `{}` — run `archx add {name}@{req_text}` to re-resolve",
                    pkg.version
                ),
            ));
        }
        roots.insert(name.clone(), req);
    }

    let mut reachable: BTreeSet<String> = BTreeSet::new();
    let mut queue: Vec<String> = roots.keys().cloned().collect();
    while let Some(name) = queue.pop() {
        if !reachable.insert(name.clone()) {
            continue;
        }
        let Some(pkg) = by_name.get(name.as_str()) else {
            continue;
        };
        for dep in &pkg.dependencies {
            if !by_name.contains_key(dep.as_str()) {
                return Err(err(
                    Code::LockfileMismatch,
                    format!(
                        "`{LOCK_FILE}` package `{}` depends on `{dep}`, which is not in the lockfile",
                        pkg.name
                    ),
                ));
            }
            if !reachable.contains(dep) {
                queue.push(dep.clone());
            }
        }
    }
    for pkg in &locked {
        if !reachable.contains(&pkg.name) {
            return Err(err(
                Code::LockfileMismatch,
                format!(
                    "`{LOCK_FILE}` contains package `{}` {} which `archx.toml` does not require — run `archx add` to refresh the lockfile or remove the entry",
                    pkg.name, pkg.version
                ),
            ));
        }
    }

    // Verify each vendored tree's checksum, then expose each package directory (and its optional
    // `src/`) as a module-resolution root.
    let mut search_roots: Vec<PathBuf> = Vec::new();
    for pkg in &locked {
        let version_text = pkg.version.to_string();
        let dir = root.join(VENDOR_DIR).join(&pkg.name).join(&version_text);
        if !dir.is_dir() {
            return Err(err(
                Code::VendorChecksumMismatch,
                format!(
                    "vendored package `{}` {version_text} is missing at `{}` — run `archx add` to re-vendor it",
                    pkg.name,
                    dir.display()
                ),
            ));
        }
        let actual = hex(&tree_hash(&dir)?);
        if actual != pkg.checksum {
            return Err(err(
                Code::VendorChecksumMismatch,
                format!(
                    "vendored package `{}` {version_text} failed its checksum: `{LOCK_FILE}` expects `{}` but `{}` hashes to `{actual}` — restore the vendored files or re-run `archx add`",
                    pkg.name,
                    pkg.checksum,
                    dir.display()
                ),
            ));
        }
        search_roots.push(dir.clone());
        let src = dir.join("src");
        if src.is_dir() {
            search_roots.push(src);
        }
    }
    Ok(search_roots)
}

// ============================================================================
// Manifest editing: insert/replace a `[dependencies]` entry without disturbing the rest.
// ============================================================================

/// Rewrites `source` so `[dependencies] name = "req"` is set, preserving every other line and
/// inserting a `[dependencies]` table at the end when absent.
pub fn set_manifest_dependency(source: &str, name: &str, req: &str) -> String {
    let newline = if source.contains("\r\n") { "\r\n" } else { "\n" };
    let lines: Vec<&str> = source.lines().collect();
    let mut out: Vec<String> = Vec::with_capacity(lines.len() + 3);
    let mut in_deps = false;
    let mut deps_header: Option<usize> = None;
    let mut deps_insert_at: Option<usize> = None;
    let mut replaced = false;
    for line in &lines {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let table = trimmed.trim_matches(|c| c == '[' || c == ']').trim();
            in_deps = table == "dependencies";
            if in_deps {
                deps_header = Some(out.len());
                deps_insert_at = Some(out.len() + 1);
            }
            out.push((*line).to_string());
            continue;
        }
        if in_deps {
            if trimmed.starts_with('#') || trimmed.is_empty() {
                out.push((*line).to_string());
                continue;
            }
            if let Some((key, _)) = trimmed.split_once('=') {
                if key.trim() == name {
                    out.push(format!("{name} = \"{req}\""));
                    replaced = true;
                    deps_insert_at = Some(out.len());
                    continue;
                }
            }
            deps_insert_at = Some(out.len() + 1);
        }
        out.push((*line).to_string());
    }
    if !replaced {
        match deps_header {
            Some(_) => {
                let at = deps_insert_at.unwrap_or(out.len());
                out.insert(at, format!("{name} = \"{req}\""));
            }
            None => {
                // Drop trailing blank lines so the appended table is separated by one blank line.
                while out.last().is_some_and(|l| l.trim().is_empty()) {
                    out.pop();
                }
                if !out.is_empty() {
                    out.push(String::new());
                }
                out.push("[dependencies]".to_string());
                out.push(format!("{name} = \"{req}\""));
            }
        }
    }
    let mut text = out.join(newline);
    if !text.ends_with(newline) {
        text.push_str(newline);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_known_vectors() {
        assert_eq!(
            hex(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(&sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq")),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn semver_ordering_handles_prereleases() {
        let v = |s: &str| Version::parse(s).unwrap();
        assert!(v("1.2.0") < v("1.3.0"));
        assert!(v("2.0.0") > v("1.99.99"));
        assert!(v("1.0.0-alpha") < v("1.0.0"));
        assert!(v("1.0.0-alpha") < v("1.0.0-alpha.1"));
        assert!(v("1.0.0-alpha.1") < v("1.0.0-beta"));
        assert!(v("1.0.0-1") < v("1.0.0-2"));
        assert!(v("1.0.0-2") < v("1.0.0-alpha"));
    }

    #[test]
    fn requirements_match_expected_versions() {
        let req = |s: &str| Requirement::parse(s).unwrap();
        let v = |s: &str| Version::parse(s).unwrap();
        assert!(req("^1.2").matches(&v("1.2.0")));
        assert!(req("^1.2").matches(&v("1.9.9")));
        assert!(!req("^1.2").matches(&v("2.0.0")));
        assert!(!req("^1.2").matches(&v("1.1.9")));
        assert!(req("^0.2.3").matches(&v("0.2.9")));
        assert!(!req("^0.2.3").matches(&v("0.3.0")));
        assert!(req("^0.0.3").matches(&v("0.0.3")));
        assert!(!req("^0.0.3").matches(&v("0.0.4")));
        assert!(req("~1.2.3").matches(&v("1.2.9")));
        assert!(!req("~1.2.3").matches(&v("1.3.0")));
        assert!(req(">=1.2").matches(&v("1.2.0")));
        assert!(req(">=1.2").matches(&v("3.0.0")));
        assert!(!req(">=1.2").matches(&v("1.1.9")));
        assert!(req("1.2.0").matches(&v("1.2.0")));
        assert!(!req("1.2.0").matches(&v("1.2.1")));
        assert!(req("*").matches(&v("9.9.9")));
        assert!(!req("^1.0").matches(&v("1.5.0-beta")));
        assert!(req("^1.5.0-beta").matches(&v("1.5.0-beta.2")));
        assert!(req(">=1.0, <2.0").matches(&v("1.5.0")));
        assert!(!req(">=1.0, <2.0").matches(&v("2.0.0")));
    }

    #[test]
    fn lockfile_round_trips_deterministically() {
        let packages = vec![
            LockedPackage {
                name: "util".to_string(),
                version: Version::parse("1.2.3").unwrap(),
                source: "registry".to_string(),
                checksum: "ab".repeat(32),
                dependencies: vec!["b".to_string(), "a".to_string()],
            },
            LockedPackage {
                name: "base".to_string(),
                version: Version::parse("1.0.0").unwrap(),
                source: "registry".to_string(),
                checksum: "cd".repeat(32),
                dependencies: vec![],
            },
        ];
        let text = render_lock(&packages);
        let parsed = parse_lock(&text).unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].name, "base");
        assert_eq!(parsed[1].name, "util");
        assert_eq!(parsed[1].dependencies, vec!["a", "b"]);
        assert_eq!(render_lock(&parsed), text);
    }

    #[test]
    fn manifest_dependency_edit_preserves_other_sections() {
        let text = "[package]\nname = \"x\"\n\n[dependencies]\nfoo = \"^1.0\"\n\n[profile.release]\nopt = 3\n";
        let updated = set_manifest_dependency(text, "foo", "^1.2");
        assert!(updated.contains("foo = \"^1.2\""), "{updated}");
        assert!(updated.contains("[profile.release]"), "{updated}");
        let added = set_manifest_dependency("[package]\nname = \"x\"\n", "bar", "^2");
        assert!(added.ends_with("[dependencies]\nbar = \"^2\"\n"), "{added}");
    }
}
