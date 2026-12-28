//! End-to-end tests for the bundled AX-042 stdlib modules: `std.collections`,
//! `std.string`, and `std.json`.
//!
//! Each fixture is compiled with the `archx` binary under test and run; helpers mirror the
//! stdlib.time/std.io integration suite (temporary project, clang availability skip).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn archx() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_archx"))
}

fn has_clang() -> bool {
    if Command::new("clang")
        .arg("--version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
    {
        return true;
    }
    if cfg!(windows) {
        return Path::new(r"C:\Program Files\LLVM\bin\clang.exe").is_file();
    }
    false
}

fn exe_path(dir: &Path, stem: &str) -> PathBuf {
    let mut p = dir.join(stem);
    if cfg!(windows) {
        p.set_extension("exe");
    }
    p
}

fn fixture(name: &str, source: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("archx-stdlib-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let text = if source.trim_start().starts_with("# archx:") {
        source.to_string()
    } else {
        format!("# archx: dialect=native, version=1\n{source}")
    };
    fs::write(dir.join("main.ax.lang"), text).unwrap();
    dir
}

fn run_fixture(dir: &Path, stem: &str) -> Option<String> {
    if !has_clang() {
        return None;
    }
    let bin = exe_path(dir, stem);
    let build = Command::new(archx())
        .arg(dir.join("main.ax.lang"))
        .arg("-o")
        .arg(&bin)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&bin).output().unwrap();
    assert!(
        run.status.success(),
        "run failed: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    Some(String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"))
}

// ============================================================================
// std.collections
// ============================================================================

#[test]
fn collections_bisect_heap_and_itertools_helpers() {
    let dir = fixture(
        "ax042-collections",
        concat!(
            "from std.collections import bisect_left, bisect_right, bisect_insort_left, ",
            "heappush, heappop, heapify, heappushpop, heapreplace, accumulate, pairwise, ",
            "chain, repeat, islice, flatten, count_values\n",
            "fn main() -> int:\n",
            "    let xs = [1, 3, 5, 7]\n",
            "    print(bisect_left(xs, 4), bisect_right(xs, 5), bisect_left(xs, 9))\n",
            "    print(bisect_insort_left(xs, 4))\n",
            "    let h: list[int] = []\n",
            "    h = heappush(h, 5)\n",
            "    h = heappush(h, 1)\n",
            "    h = heappush(h, 3)\n",
            "    h = heappush(h, 4)\n",
            "    h = heappush(h, 2)\n",
            "    let p = heappop(h)\n",
            "    print(p[0], p[1])\n",
            "    print(heapify([9, 4, 7, 1, 2]))\n",
            "    let r = heapreplace([1, 3, 4], 2)\n",
            "    print(r[0], r[1])\n",
            "    let q = heappushpop([1, 3, 4], 0)\n",
            "    print(q[0], q[1])\n",
            "    print(accumulate([1, 2, 3, 4]))\n",
            "    print(pairwise([10, 20, 30]))\n",
            "    print(chain([1, 2], [3]), repeat(7, 3), islice([0, 1, 2, 3, 4], 1, 4), flatten([[1], [], [2, 3]]))\n",
            "    let counts = count_values([\"a\", \"b\", \"a\", \"c\", \"a\"])\n",
            "    print(counts[\"a\"], counts[\"b\"], counts[\"c\"], len(counts))\n",
            "    return 0\n",
        ),
    );
    let Some(out) = run_fixture(&dir, "collections") else {
        return;
    };
    assert_eq!(
        out,
        concat!(
            "2 3 4\n",
            "[1, 3, 4, 5, 7]\n",
            "1 [2, 4, 3, 5]\n",
            "[1, 2, 7, 4, 9]\n",
            "1 [2, 3, 4]\n",
            "0 [1, 3, 4]\n",
            "[1, 3, 6, 10]\n",
            "[(10, 20), (20, 30)]\n",
            "[1, 2, 3] [7, 7, 7] [1, 2, 3] [1, 2, 3]\n",
            "3 1 1 3\n",
        ),
        "collections helper output differed"
    );
}

#[test]
fn collections_deque_is_a_bounded_circular_buffer() {
    let dir = fixture(
        "ax042-deque",
        concat!(
            "from std.collections import Deque\n",
            "fn main() -> int:\n",
            "    let d = Deque(3)\n",
            "    d.push_back(1)\n",
            "    d.push_back(2)\n",
            "    d.push_back(3)\n",
            "    d.push_back(4)\n",
            "    print(d.to_list(), d.front(), d.back(), d.len())\n",
            "    d.push_front(9)\n",
            "    print(d.to_list())\n",
            "    print(d.pop_front(), d.pop_back(), d.to_list())\n",
            "    return 0\n",
        ),
    );
    let Some(out) = run_fixture(&dir, "deque") else {
        return;
    };
    assert_eq!(
        out,
        "[2, 3, 4] 2 4 3\n[9, 2, 3]\n9 3 [2]\n",
        "deque output differed"
    );
}

// ============================================================================
// std.string
// ============================================================================

#[test]
fn string_helpers_match_their_native_byte_contract() {
    let dir = fixture(
        "ax042-string",
        concat!(
            "from std.string import is_ascii, is_blank, is_title, is_identifier, capitalize, ",
            "title, swapcase, ljust, rjust, center, lstrip_chars, rstrip_chars, strip_chars, ",
            "count_sub, find_last, remove_prefix, remove_suffix, common_prefix, common_suffix, ",
            "lines, words, truncate, char_freq\n",
            "fn main() -> int:\n",
            "    print(is_ascii(\"abc\"), is_ascii(\"caf\u{e9}\"), is_blank(\"\"), is_blank(\" \\t\"), is_blank(\"x\"))\n",
            "    print(is_title(\"Hello World\"), is_title(\"hello\"), is_identifier(\"foo_bar\"), is_identifier(\"1x\"))\n",
            "    print(capitalize(\"hELLO\"), title(\"hello wORLD\"), swapcase(\"AbC\"))\n",
            "    print(ljust(\"hi\", 5, \".\"), rjust(\"hi\", 5, \".\"), center(\"hi\", 5, \".\"))\n",
            "    print(lstrip_chars(\"xxhiyy\", \"xy\"), rstrip_chars(\"xxhiyy\", \"xy\"), strip_chars(\"xxhiyy\", \"xy\"))\n",
            "    print(count_sub(\"banana\", \"ana\"), find_last(\"banana\", \"ana\"), remove_prefix(\"foobar\", \"foo\"), remove_suffix(\"foobar\", \"bar\"))\n",
            "    print(common_prefix(\"foobar\", \"foobaz\"), common_suffix(\"foobar\", \"foobaz\"))\n",
            "    print(lines(\"a\\nb\\n\"), words(\" a  b\\tc \"))\n",
            "    print(truncate(\"hello world\", 8, \"...\"), truncate(\"hi\", 5, \"..\"), truncate(\"hello\", 0, \"...\"))\n",
            "    let freq = char_freq(\"aba\")\n",
            "    print(freq[\"a\"], freq[\"b\"], len(freq))\n",
            "    return 0\n",
        ),
    );
    let Some(out) = run_fixture(&dir, "string") else {
        return;
    };
    assert_eq!(
        out,
        concat!(
            "true false true true false\n",
            "true false true false\n",
            "Hello Hello World aBc\n",
            "hi... ...hi ..hi.\n",
            "hiyy xxhi hi\n",
            "1 3 bar foo\n",
            "fooba \n",
            "[a, b] [a, b, c]\n",
            "hello... hi \n",
            "2 1 2\n",
        ),
        "string helper output differed"
    );
}

#[test]
fn bare_stdlib_aliases_resolve_collections_string_and_json() {
    let dir = fixture(
        "ax042-bare",
        concat!(
            "from collections import repeat\n",
            "from string import swapcase\n",
            "from json import loads, dumps\n",
            "fn main() -> int:\n",
            "    print(repeat(4, 2), swapcase(\"Ab\"))\n",
            "    print(dumps(loads(\"{\\\"k\\\": [1, true]}\")))\n",
            "    return 0\n",
        ),
    );
    let Some(out) = run_fixture(&dir, "bare") else {
        return;
    };
    assert_eq!(out, "[4, 4] aB\n{\"k\": [1, true]}\n");
}

// ============================================================================
// std.json
// ============================================================================

#[test]
fn json_roundtrips_python_shaped_documents_in_order() {
    let dir = fixture(
        "ax042-json-roundtrip",
        concat!(
            "from std.json import loads, dumps\n",
            "fn main() -> int:\n",
            "    let v = loads(\"{\\\"name\\\": \\\"caf\u{e9}\\\", \\\"nums\\\": [0, -0, 10, 1.0, 1e20, 1e-7, -2.5], \\\"flags\\\": [true, false, null], \\\"nested\\\": {\\\"q\\\": \\\"line\\\\nbreak\\\\t\\\\\\\"q\\\\\\\"\\\"}, \\\"emoji\\\": \\\"\\\\ud83d\\\\ude00\\\"}\")\n",
            "    print(dumps(v))\n",
            "    print(len(v[\"emoji\"]), v[\"name\"], v[\"nums\"][2], v[\"flags\"][0], v[\"nested\"][\"q\"][0] == \"l\")\n",
            "    return 0\n",
        ),
    );
    let Some(out) = run_fixture(&dir, "json_roundtrip") else {
        return;
    };
    let expected = concat!(
        "{\"name\": \"caf\\u00e9\", \"nums\": [0, 0, 10, 1.0, 1e+20, 1e-07, -2.5], ",
        "\"flags\": [true, false, null], \"nested\": {\"q\": \"line\\nbreak\\t\\\"q\\\"\"}, ",
        "\"emoji\": \"\\ud83d\\ude00\"}\n",
        "4 caf\u{e9} 10 true true\n",
    );
    assert_eq!(out, expected, "JSON round-trip output differed");
}

#[test]
fn json_dumps_escapes_unicode_and_formats_float_edges() {
    let dir = fixture(
        "ax042-json-dumps",
        concat!(
            "from std.json import loads, dumps, dumps_pretty\n",
            "fn main() -> int:\n",
            "    print(dumps(\"a\\\"b\\\\c/\" + chr(1) + chr(127) + \"\u{e9}\u{1f600}\"))\n",
            "    print(dumps_pretty(loads(\"{\\\"a\\\":[1,{}],\\\"b\\\":[]}\"), 2))\n",
            "    let nan = loads(\"NaN\")\n",
            "    print(nan != nan, dumps(nan), dumps(loads(\"Infinity\")), dumps(loads(\"-Infinity\")))\n",
            "    print(dumps(1.7976931348623157e308), dumps(1e-7), dumps(1.0), dumps(-0.0))\n",
            "    return 0\n",
        ),
    );
    let Some(out) = run_fixture(&dir, "json_dumps") else {
        return;
    };
    let expected = concat!(
        "\"a\\\"b\\\\c/\\u0001\\u007f\\u00e9\\ud83d\\ude00\"\n",
        "{\n",
        "  \"a\": [\n",
        "    1,\n",
        "    {}\n",
        "  ],\n",
        "  \"b\": []\n",
        "}\n",
        "true NaN Infinity -Infinity\n",
        "1.7976931348623157e+308 1e-07 1.0 -0.0\n",
    );
    assert_eq!(out, expected, "JSON dumps output differed");
}

#[test]
fn json_try_loads_rejects_malformed_documents_without_trapping() {
    let dir = fixture(
        "ax042-json-malformed",
        concat!(
            "from std.json import try_loads, is_valid\n",
            "fn main() -> int:\n",
            "    let bad = [\"\", \"[1,]\", \"{\\\"a\\\": 1,}\", \"{\\\"a\\\" 1}\", \"01\", \"-\", \"1.\", \".5\", \"1e\", \"\\\"unterminated\", \"\\\"bad\\\\x\\\"\", \"[1] trailing\", \"nul\", \"tru\", \"NaN1\", \"{}{}\"]\n",
            "    for t in bad:\n",
            "        let ok, value = try_loads(t)\n",
            "        if ok:\n",
            "            print(\"unexpected ok: \" + t)\n",
            "        else:\n",
            "            print(\"bad\")\n",
            "    let ok, value = try_loads(\"[1, 2]\")\n",
            "    print(ok, value[0], value[1])\n",
            "    print(is_valid(\"{\\\"a\\\": [1, true, null]}\"), is_valid(\"[1,]\"))\n",
            "    let ctrl = \"\\\"a\" + chr(10) + \"b\\\"\"\n",
            "    let ok2, value2 = try_loads(ctrl)\n",
            "    print(ok2)\n",
            "    return 0\n",
        ),
    );
    let Some(out) = run_fixture(&dir, "json_malformed") else {
        return;
    };
    let mut expected = String::new();
    for _ in 0..16 {
        expected.push_str("bad\n");
    }
    expected.push_str("true 1 2\ntrue false\nfalse\n");
    assert_eq!(out, expected, "malformed JSON handling differed");
}
