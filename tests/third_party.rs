//! AX-119: third-party-style program validation.
//!
//! Each test compiles one program from `examples/third_party/` with the freshly built `archx`
//! binary into an isolated temporary directory (so the bundled-stdlib object cache is rebuilt
//! for this compiler build) and checks its self-test, CLI happy path, and representative error
//! paths.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn archx() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_archx"))
}

fn has_clang() -> bool {
    if let Ok(cc) = std::env::var("ARCHX_CC") {
        if Path::new(&cc).is_file() {
            return true;
        }
    }
    if Command::new("clang")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
    {
        return true;
    }
    cfg!(windows) && Path::new(r"C:\Program Files\LLVM\bin\clang.exe").is_file()
}

fn exe_path(dir: &Path, stem: &str) -> PathBuf {
    let mut p = dir.join(stem);
    if cfg!(windows) {
        p.set_extension("exe");
    }
    p
}

fn norm(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

struct Program {
    dir: PathBuf,
    iso: PathBuf,
    exe: PathBuf,
}

fn compile_third_party(tag: &str, rel: &str, file_name: &str) -> Option<Program> {
    if !has_clang() {
        eprintln!("skipping third_party/{tag}: clang not found");
        return None;
    }
    let dir = std::env::temp_dir().join(format!(
        "archx-third-party-{tag}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let iso = dir.join("tmp");
    fs::create_dir_all(&iso).unwrap();
    let src = dir.join(file_name);
    let repo_src = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples/third_party")
        .join(rel);
    fs::copy(&repo_src, &src).unwrap_or_else(|e| {
        panic!("failed to copy {}: {e}", repo_src.display());
    });
    let exe = exe_path(&dir, tag);
    let out = Command::new(archx())
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .env("TMPDIR", &iso)
        .env("TEMP", &iso)
        .env("TMP", &iso)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compiling {} failed:\n{}",
        rel,
        String::from_utf8_lossy(&out.stderr)
    );
    Some(Program { dir, iso, exe })
}

fn run(prog: &Program, args: &[&str], stdin_data: Option<&[u8]>) -> Output {
    let mut child = Command::new(&prog.exe)
        .args(args)
        .current_dir(&prog.dir)
        .env("TMPDIR", &prog.iso)
        .env("TEMP", &prog.iso)
        .env("TMP", &prog.iso)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Some(data) = stdin_data {
        child.stdin.as_mut().unwrap().write_all(data).unwrap();
    }
    drop(child.stdin.take());
    child.wait_with_output().unwrap()
}


#[test]
fn taskctl_cli_lifecycle_and_error_paths() {
    let Some(p) = compile_third_party("taskctl", "cli_tool/taskctl.archx.lang", "taskctl.archx.lang")
    else {
        return;
    };

    let st = run(&p, &["--self-test"], None);
    assert!(st.status.success(), "stderr: {}", norm(&st.stderr));
    assert_eq!(norm(&st.stdout), "taskctl self-test: 36 passed, 0 failed\n");

    let out = run(&p, &["--file", "tasks.db", "list"], None);
    assert!(out.status.success());
    assert_eq!(norm(&out.stdout), "tasks: no tasks\n");

    let out = run(
        &p,
        &["--file", "tasks.db", "add", "write", "docs", "--priority", "high"],
        None,
    );
    assert!(out.status.success());
    assert_eq!(norm(&out.stdout), "added #1: write docs\n");
    let out = run(&p, &["--file", "tasks.db", "add", "ship", "release"], None);
    assert!(out.status.success());
    assert_eq!(norm(&out.stdout), "added #2: ship release\n");
    let out = run(
        &p,
        &["--file", "tasks.db", "add", "cafe", "note", "--priority=low"],
        None,
    );
    assert!(out.status.success());
    assert_eq!(norm(&out.stdout), "added #3: cafe note\n");

    let out = run(
        &p,
        &["--file", "tasks.db", "list", "--open", "--sort", "priority"],
        None,
    );
    assert!(out.status.success());
    assert_eq!(
        norm(&out.stdout),
        "tasks (3):\n  #1 [ ] (high) write docs\n  #2 [ ] (normal) ship release\n  #3 [ ] (low) cafe note\n"
    );

    let out = run(&p, &["--file", "tasks.db", "done", "1"], None);
    assert!(out.status.success());
    assert_eq!(norm(&out.stdout), "done #1: write docs\n");
    let out = run(&p, &["--file", "tasks.db", "done", "1"], None);
    assert!(out.status.success());
    assert_eq!(norm(&out.stdout), "task #1 is already done\n");
    let out = run(&p, &["--file", "tasks.db", "list", "--done"], None);
    assert!(out.status.success());
    assert_eq!(
        norm(&out.stdout),
        "tasks (1):\n  #1 [x] (high) write docs\n"
    );

    let out = run(&p, &["--file", "tasks.db", "search", "DOCS"], None);
    assert!(out.status.success());
    assert_eq!(
        norm(&out.stdout),
        "search `DOCS` (1):\n  #1 [x] (high) write docs\n"
    );
    let out = run(&p, &["--file", "tasks.db", "search", "nope"], None);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(norm(&out.stdout), "search: no matches for `nope`\n");

    let out = run(&p, &["--file", "tasks.db", "stats"], None);
    assert!(out.status.success());
    assert_eq!(
        norm(&out.stdout),
        "total=3 open=2 done=1 high=1 normal=1 low=1 complete=33.3%\n"
    );

    let out = run(&p, &["--file", "tasks.db", "remove", "2"], None);
    assert!(out.status.success());
    assert_eq!(norm(&out.stdout), "removed #2: ship release\n");
    let out = run(&p, &["--file", "tasks.db", "stats"], None);
    assert!(out.status.success());
    assert_eq!(
        norm(&out.stdout),
        "total=2 open=1 done=1 high=1 normal=0 low=1 complete=50.0%\n"
    );

    let out = run(&p, &["--file", "tasks.db", "remove", "99"], None);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(norm(&out.stderr), "taskctl: task #99 not found\n");

    let out = run(&p, &["--file", "tasks.db", "done", "abc"], None);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(norm(&out.stderr), "taskctl: invalid task id `abc`\n");
    let out = run(
        &p,
        &["--file", "tasks.db", "add", "x", "--priority", "urgent"],
        None,
    );
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        norm(&out.stderr),
        "taskctl: invalid priority `urgent` (expected high, normal, or low)\n"
    );
    let out = run(&p, &["--file", "tasks.db", "stats", "--extra"], None);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(norm(&out.stderr), "taskctl: stats takes no arguments\n");
    let out = run(&p, &["--file", "tasks.db", "bogus"], None);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(norm(&out.stderr), "taskctl: unknown command `bogus`\n");
    // DIAGNOSTIC PROBE (run 53000564912): minimal shapes pass; --emit-ir is
    // root-module-only so manual ASan linking fails. Next: verbatim
    // split_global_options + main prologue/try/excepts vs real argv, and a
    // UBSan driver build of the same source.
    let probe_report: String = {
        let head = "from std.sys import argv, exit\nfrom std.io import stderr\n";
        let split_fn = concat!(
            "def split_global_options(args: list[str]) -> tuple[str, list[str]]:\n",
            "    path = \"tasks.db\"\n    rest: list[str] = []\n    i = 0\n",
            "    while i < len(args):\n        a = args[i]\n",
            "        if a == \"--file\":\n            if i + 1 >= len(args):\n",
            "                raise ValueError(\"missing value after --file\")\n",
            "            path = args[i + 1]\n            i += 2\n",
            "        elif a.startswith(\"--file=\"):\n            path = a[7:]\n",
            "            if len(path) == 0:\n                raise ValueError(\"empty path in --file=\")\n",
            "            i += 1\n        else:\n            rest.append(a)\n            i += 1\n",
            "    return path, rest\n\n"
        );
        let main_fn = concat!(
            "def usage() -> str:\n    return \"usage\"\n\n",
            "def main() -> int:\n    raw = argv()\n    args: list[str] = []\n",
            "    for i, a in enumerate(raw):\n        if i > 0:\n            args.append(a)\n",
            "    if len(args) == 0:\n        print(usage())\n        return 2\n",
            "    if args[0] == \"--help\" or args[0] == \"help\":\n",
            "        print(usage())\n        return 0\n",
            "    try:\n        path, rest = split_global_options(args)\n",
            "        if len(rest) == 0:\n",
            "            print(\"taskctl: missing command\", file=stderr())\n            return 2\n",
            "        cmd = rest[0]\n        print(f\"taskctl: unknown command `{cmd}`\", file=stderr())\n",
            "        return 2\n    except ValueError as e:\n",
            "        print(f\"taskctl: {e}\", file=stderr())\n        return 2\n",
            "    except RuntimeError as e:\n",
            "        print(f\"taskctl: {e}\", file=stderr())\n        return 3\n\n"
        );
        let exit_tail = concat!(
            "if __name__ == \"__main__\":\n    code = main()\n",
            "    if code != 0:\n        exit(code)\n"
        );
        let body = format!("{split_fn}{main_fn}{exit_tail}");
        let mut report = String::new();
        for (name, extra) in [
            ("realshape", Vec::<String>::new()),
            ("realshape-ubsan", vec!["--sanitizer=ubsan".to_string()]),
        ] {
            let dir =
                std::env::temp_dir().join(format!("archx-probe-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            let src = dir.join("probe.archx.lang");
            let full = format!("# archx: dialect=compat, version=1\n{head}{body}");
            fs::write(&src, full).unwrap();
            let exe = exe_path(&dir, "probe");
            let mut cmd = Command::new(archx());
            cmd.arg(&src).arg("-o").arg(&exe).args(&extra);
            let build = cmd.output().unwrap();
            if !build.status.success() {
                let se = String::from_utf8_lossy(&build.stderr).to_string();
                let head2: String = se.chars().take(600).collect();
                report.push_str(&format!("{name}: BUILD FAILED {head2}\n"));
                continue;
            }
            let out = Command::new(&exe)
                .args(["--file"])
                .env("UBSAN_OPTIONS", "halt_on_error=1:print_stacktrace=1")
                .output()
                .unwrap();
            let so = String::from_utf8_lossy(&out.stdout).to_string();
            let se = String::from_utf8_lossy(&out.stderr).to_string();
            let head2: String = se.chars().take(2400).collect();
            report.push_str(&format!(
                "{name}: status={:?} stdout={so:?} stderr={head2:?}\n",
                out.status
            ));
            let _ = fs::remove_dir_all(&dir);
        }
        report
    };
    let out = run(&p, &["--file"], None);
    assert_eq!(
        out.status.code(),
        Some(2),
        "status: {:?}\nstdout: {}\nstderr: {}\nprobe:\n{}",
        out.status,
        norm(&out.stdout),
        norm(&out.stderr),
        probe_report
    );
    assert_eq!(norm(&out.stderr), "taskctl: missing value after --file\n");

    fs::write(p.dir.join("bad.db"), "bad\n").unwrap();
    let out = run(&p, &["--file", "bad.db", "list"], None);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        norm(&out.stderr),
        "taskctl: corrupt task store at line 1: expected 4 fields\n"
    );

    let out = run(&p, &["--help"], None);
    assert!(out.status.success());
    assert_eq!(
        norm(&out.stdout),
        concat!(
            "taskctl - persistent task tracker\n",
            "usage: taskctl [--file <path>] <command> [options]\n",
            "\n",
            "commands:\n",
            "  add <title...> [--priority high|normal|low]\n",
            "  list [--open|--done|--all] [--sort id|priority|title]\n",
            "  done <id>\n",
            "  remove <id>\n",
            "  search <text...>\n",
            "  stats\n",
            "  --self-test\n",
            "  --help\n"
        )
    );
}

#[test]
fn jsonkit_strict_parser_formatter_and_error_paths() {
    let Some(p) = compile_third_party("jsonkit", "json_parser/jsonkit.archx.lang", "jsonkit.archx.lang")
    else {
        return;
    };

    let st = run(&p, &["--self-test"], None);
    assert!(st.status.success(), "stderr: {}", norm(&st.stderr));
    assert_eq!(norm(&st.stdout), "jsonkit self-test: 61 passed, 0 failed\n");

    let out = run(&p, &["--check"], Some(br#"{"a":1,"b":[true,null]}"#));
    assert!(out.status.success());
    assert_eq!(norm(&out.stdout), "valid JSON\n");

    let out = run(&p, &["--compact"], Some(br#"{"a": 1, "b": [true, "x"]}"#));
    assert!(out.status.success());
    assert_eq!(norm(&out.stdout), "{\"a\":1,\"b\":[true,\"x\"]}\n");

    let out = run(&p, &["--pretty", "2"], Some(br#"{"a":1,"b":[2,3]}"#));
    assert!(out.status.success());
    assert_eq!(
        norm(&out.stdout),
        "{\n  \"a\": 1,\n  \"b\": [\n    2,\n    3\n  ]\n}\n"
    );

    let out = run(&p, &["--indent=2"], Some(br#"{"a":1}"#));
    assert!(out.status.success());
    assert_eq!(norm(&out.stdout), "{\n  \"a\": 1\n}\n");

    fs::write(p.dir.join("data.json"), "{\"z\":1}").unwrap();
    let out = run(&p, &["data.json"], None);
    assert!(out.status.success());
    assert_eq!(norm(&out.stdout), "{\n    \"z\": 1\n}\n");

    let out = run(&p, &[], Some(br#""caf\u00e9""#));
    assert!(out.status.success());
    assert_eq!(norm(&out.stdout), "\"caf\\u00e9\"\n");

    let out = run(&p, &["--check"], Some(b"{bad}"));
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        norm(&out.stderr),
        "jsonkit: expected string key in object at line 1, column 2\n"
    );
    let out = run(&p, &["--check"], Some(br#"{"a": 01}"#));
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        norm(&out.stderr),
        "jsonkit: leading zero in number at line 1, column 8\n"
    );
    let out = run(&p, &["--check"], Some(b""));
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        norm(&out.stderr),
        "jsonkit: empty input at line 1, column 1\n"
    );

    let out = run(&p, &["--bogus"], None);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(norm(&out.stderr), "jsonkit: unknown option `--bogus`\n");
    let out = run(&p, &["no_such_file.json"], None);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        norm(&out.stderr),
        "jsonkit: no such file: no_such_file.json\n"
    );
    let out = run(&p, &["--indent=x"], Some(b"{}"));
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        norm(&out.stderr),
        "jsonkit: --indent needs a non-negative integer\n"
    );

    let out = run(&p, &["--help"], None);
    assert!(out.status.success());
    assert!(norm(&out.stdout).contains("jsonkit - strict JSON parser and formatter"));
}

#[test]
fn connect_four_game_ai_and_error_paths() {
    let Some(p) = compile_third_party(
        "connect_four",
        "game/connect_four.archx.lang",
        "connect_four.archx.lang",
    ) else {
        return;
    };

    let st = run(&p, &["--self-test"], None);
    assert!(st.status.success(), "stderr: {}", norm(&st.stderr));
    assert_eq!(
        norm(&st.stdout),
        "connect_four self-test: 25 passed, 0 failed\n"
    );

    let out = run(&p, &[], Some(b"q\n"));
    assert!(out.status.success());
    let board_empty = "  0 1 2 3 4 5 6\n0 . . . . . . .\n1 . . . . . . .\n2 . . . . . . .\n3 . . . . . . .\n4 . . . . . . .\n5 . . . . . . .\n";
    let expected_quit = format!(
        "Connect Four: you are X, AI is O. Columns 0-6.\n{board_empty}Your move (0-6, q to quit):\nBye.\n"
    );
    assert_eq!(norm(&out.stdout), expected_quit);

    let out = run(&p, &[], Some(b"3\nq\n"));
    assert!(out.status.success());
    let board_after_human =
        "  0 1 2 3 4 5 6\n0 . . . . . . .\n1 . . . . . . .\n2 . . . . . . .\n3 . . . . . . .\n4 . . . . . . .\n5 . . . X . . .\n";
    let board_after_ai =
        "  0 1 2 3 4 5 6\n0 . . . . . . .\n1 . . . . . . .\n2 . . . . . . .\n3 . . . . . . .\n4 . . . O . . .\n5 . . . X . . .\n";
    let expected_play = format!(
        "Connect Four: you are X, AI is O. Columns 0-6.\n{board_empty}Your move (0-6, q to quit):\n\
{board_after_human}AI plays column 3\n{board_after_ai}Your move (0-6, q to quit):\nBye.\n"
    );
    assert_eq!(norm(&out.stdout), expected_play);

    let out = run(&p, &["--help"], None);
    assert!(out.status.success());
    assert_eq!(
        norm(&out.stdout),
        "connect_four [--ai-first] | --self-test | --help\n"
    );
    let out = run(&p, &["--bogus"], None);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        norm(&out.stderr),
        "connect_four: unknown option `--bogus`\n"
    );
    let out = run(&p, &["--self-test", "extra"], None);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(norm(&out.stderr), "connect_four: too many arguments\n");
}

#[test]
fn pipeline_csv_formats_filters_and_error_paths() {
    let Some(p) = compile_third_party(
        "pipeline",
        "data_pipeline/pipeline.archx.lang",
        "pipeline.archx.lang",
    ) else {
        return;
    };

    let st = run(&p, &["--self-test"], None);
    assert!(st.status.success(), "stderr: {}", norm(&st.stderr));
    assert_eq!(norm(&st.stdout), "pipeline self-test: 42 passed, 0 failed\n");

    let csv = b"date,region,product,units,unit_price,channel\n\
2026-01-01,north,Widget,2,10.5,web\n\
2026-01-02,south,Gadget,1,20,store\n\
2026-01-03,north,Widget,1,9.5,web\n\
bad,row\n";
    let skipped_err = "pipeline: skipped row 5: expected 6 columns, found 2\n\
pipeline: 1 row(s) skipped\n";

    let out = run(&p, &[], Some(csv));
    assert!(out.status.success());
    assert_eq!(
        norm(&out.stdout),
        concat!(
            "orders=3 units=4 revenue=50.50 avg=16.83 median=20.00\n",
            "regions:\n",
            "  north: orders=2 units=3 revenue=30.50 share=60.4% top=Widget\n",
            "  south: orders=1 units=1 revenue=20.00 share=39.6% top=Gadget\n",
            "top_products:\n",
            "  Widget: revenue=30.50 units=3\n",
            "  Gadget: revenue=20.00 units=1\n"
        )
    );
    assert_eq!(norm(&out.stderr), skipped_err);

    let out = run(&p, &["--format=json"], Some(csv));
    assert!(out.status.success());
    assert_eq!(
        norm(&out.stdout),
        "{\"orders\": 3, \"units\": 4, \"revenue\": 50.5, \"avg_order\": 16.833333333333332, \"median_order\": 20.0, \"skipped\": 1, \"regions\": [{\"region\": \"north\", \"orders\": 2, \"units\": 3, \"revenue\": 30.5, \"top_product\": \"Widget\"}, {\"region\": \"south\", \"orders\": 1, \"units\": 1, \"revenue\": 20.0, \"top_product\": \"Gadget\"}], \"top_products\": [{\"product\": \"Widget\", \"units\": 3, \"revenue\": 30.5}, {\"product\": \"Gadget\", \"units\": 1, \"revenue\": 20.0}]}\n"
    );
    assert_eq!(norm(&out.stderr), skipped_err);

    let out = run(&p, &["--format=csv", "--top=1"], Some(csv));
    assert!(out.status.success());
    assert_eq!(
        norm(&out.stdout),
        "region,orders,units,revenue,share,top_product\n\
north,2,3,30.50,60.4,Widget\n\
south,1,1,20.00,39.6,Gadget\n"
    );
    assert_eq!(norm(&out.stderr), skipped_err);

    let out = run(&p, &["--strict"], Some(csv));
    assert_eq!(out.status.code(), Some(1));
    assert!(norm(&out.stdout).starts_with("orders=3 units=4"));

    let out = run(&p, &["--region=north", "--format=csv"], Some(csv));
    assert!(out.status.success());
    assert_eq!(
        norm(&out.stdout),
        "region,orders,units,revenue,share,top_product\n\
north,2,3,30.50,100.0,Widget\n"
    );

    let out = run(&p, &["--min-amount=50"], Some(csv));
    assert!(out.status.success());
    assert_eq!(
        norm(&out.stdout),
        concat!(
            "orders=0 units=0 revenue=0.00 avg=0.00 median=0.00\n",
            "regions:\n",
            "  (none)\n",
            "top_products:\n",
            "  (none)\n"
        )
    );

    let unicode_csv = "date,region,product,units,unit_price,channel\n\
2026-01-01,north,Caf\u{e9} Widget,2,10.5,web\n"
        .as_bytes();
    let out = run(&p, &["--format=json"], Some(unicode_csv));
    assert!(out.status.success());
    assert!(norm(&out.stdout).contains("\"product\": \"Caf\\u00e9 Widget\""));

    for (args, stdin_data, code, err) in [
        (
            vec!["--format=xml"],
            Some(&b""[..]),
            2,
            "pipeline: unknown format `xml`\n",
        ),
        (
            vec!["--min-amount=abc"],
            Some(&b""[..]),
            2,
            "pipeline: invalid --min-amount `abc`\n",
        ),
        (
            vec!["--top=0"],
            Some(&b""[..]),
            2,
            "pipeline: --top must be at least 1\n",
        ),
        (
            vec!["--bogus"],
            Some(&b""[..]),
            2,
            "pipeline: unknown option `--bogus`\n",
        ),
        (
            vec!["no_such.csv"],
            None,
            2,
            "pipeline: no such file: no_such.csv\n",
        ),
        (
            vec![],
            Some(&b"date,region\n2026-01-01,x\n"[..]),
            2,
            "pipeline: missing required CSV column `product`\n",
        ),
        (
            vec![],
            Some(&b""[..]),
            2,
            "pipeline: empty CSV input\n",
        ),
    ] {
        let out = run(&p, &args, stdin_data);
        assert_eq!(out.status.code(), Some(code), "args: {args:?}");
        assert_eq!(norm(&out.stderr), err, "args: {args:?}");
    }
}

#[test]
fn webish_http_api_and_error_paths() {
    let Some(p) = compile_third_party(
        "webish",
        "web_server/webish.archx.lang",
        "webish.archx.lang",
    ) else {
        return;
    };

    let st = run(&p, &["--self-test"], None);
    assert!(st.status.success(), "stderr: {}", norm(&st.stderr));
    assert_eq!(norm(&st.stdout), "webish self-test: 53 passed, 0 failed\n");

    let out = run(&p, &["--help"], None);
    assert!(out.status.success());
    assert_eq!(norm(&out.stdout), "webish [--self-test] | --help\n");

    let out = run(&p, &[], Some(b"GET /health HTTP/1.1\r\nHost: t\r\n\r\n"));
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "HTTP/1.1 200 OK\r\n\
Content-Type: application/json\r\n\
Content-Length: 28\r\n\
Server: webish/0.1\r\n\
\r\n\
{\"status\":\"ok\",\"requests\":1}"
    );

    let item_body = "{\"name\":\"Caf\u{e9} Widget\",\"qty\":3}";
    let raw_create = format!(
        "POST /api/items HTTP/1.1\r\nHost: t\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        item_body.len(),
        item_body
    );
    let out = run(&p, &[], Some(raw_create.as_bytes()));
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "HTTP/1.1 201 Created\r\n\
Content-Type: application/json\r\n\
Content-Length: 40\r\n\
Server: webish/0.1\r\n\
Location: /api/items/1\r\n\
\r\n\
{\"id\":\"1\",\"name\":\"Caf\u{e9} Widget\",\"qty\":3}"
    );

    let out = run(&p, &[], Some(b"GET /api/items/99 HTTP/1.1\r\nHost: t\r\n\r\n"));
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "HTTP/1.1 404 Not Found\r\n\
Content-Type: application/json\r\n\
Content-Length: 26\r\n\
Server: webish/0.1\r\n\
\r\n\
{\"error\":\"item not found\"}"
    );

    let out = run(
        &p,
        &[],
        Some(b"POST /api/items HTTP/1.1\r\nContent-Length: 2000000\r\n\r\n"),
    );
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "HTTP/1.1 413 Payload Too Large\r\n\
Content-Type: application/json\r\n\
Content-Length: 29\r\n\
Server: webish/0.1\r\n\
\r\n\
{\"error\":\"payload too large\"}"
    );

    let out = run(&p, &[], Some(b"GARBAGE\r\n\r\n"));
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout)
        .starts_with("HTTP/1.1 400 Bad Request\r\n"));
    assert!(String::from_utf8_lossy(&out.stdout)
        .contains("{\"error\":\"malformed request line\"}"));

    let out = run(
        &p,
        &[],
        Some(b"POST /api/items HTTP/1.1\r\nContent-Length: nope\r\n\r\n"),
    );
    assert!(String::from_utf8_lossy(&out.stdout)
        .starts_with("HTTP/1.1 400 Bad Request\r\n"));
    let out = run(
        &p,
        &[],
        Some(b"POST /api/items HTTP/1.1\r\nContent-Length: 10\r\n\r\nabc"),
    );
    assert!(String::from_utf8_lossy(&out.stdout)
        .starts_with("HTTP/1.1 400 Bad Request\r\n"));

    // Pipelined create/list/query/reset flow keeps request framing and CRUD state consistent.
    let first = "{\"name\":\"a\",\"qty\":1}";
    let second = "{\"name\":\"Caf\u{e9} b\",\"qty\":2}";
    let pipelined = format!(
        "GET /health HTTP/1.1\r\n\r\n\
POST /api/items HTTP/1.1\r\nContent-Length: {}\r\n\r\n{}\
POST /api/items HTTP/1.1\r\nContent-Length: {}\r\n\r\n{}\
GET /api/items HTTP/1.1\r\n\r\n\
GET /api/items?q=caf%C3%A9 HTTP/1.1\r\n\r\n\
GET /health HTTP/1.1\r\n\r\n",
        first.len(),
        first,
        second.len(),
        second
    );
    let out = run(&p, &[], Some(pipelined.as_bytes()));
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(text.matches("HTTP/1.1 ").count(), 6);
    assert!(text.contains("\"count\":2"));
    assert!(text.contains("\"id\":\"2\""));
    assert!(text.contains("\"count\":1"));
    assert!(text.contains("\"requests\":6"));

    let out = run(&p, &["--bogus"], None);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(norm(&out.stderr), "webish: unknown option `--bogus`\n");
    let out = run(&p, &["--self-test", "extra"], None);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(norm(&out.stderr), "webish: too many arguments\n");
}
