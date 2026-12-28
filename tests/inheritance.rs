//! AX-052 acceptance tests: class inheritance, `super()`, vtables/devirtualization and
//! trait/protocol interfaces.
//!
//! The compat tests compile the *same bytes* as Python where the source is legal Python and
//! compare stdout byte-for-byte against CPython; the native tests assert behavior plus LLVM IR
//! evidence (direct `fastcc` calls when devirtualized, vtable loads when dynamic, and the plain
//! value `%ArchxStruct_Pair` layout for the unaffected native struct path).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

fn archx() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_archx"))
}

fn python_cmd() -> Option<String> {
    for name in ["python3", "python"] {
        if Command::new(name)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Some(name.to_string());
        }
    }
    None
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
    if cfg!(windows) && Path::new(r"C:\Program Files\LLVM\bin\clang.exe").is_file() {
        return true;
    }
    false
}

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("archx-ax052-{tag}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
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

fn compile_source(tag: &str, file_name: &str, source: &str) -> (PathBuf, PathBuf) {
    let dir = temp_dir(tag);
    let src = dir.join(file_name);
    fs::write(&src, source).unwrap();
    let exe = exe_path(&dir, tag);
    let out = Command::new(archx())
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "archx compile failed for {}:\n{}",
        file_name,
        String::from_utf8_lossy(&out.stderr)
    );
    (dir, exe)
}

fn run_exe(dir: &Path, exe: &Path) -> Output {
    Command::new(exe).current_dir(dir).output().unwrap()
}

fn emit_ir(tag: &str, file_name: &str, source: &str) -> (PathBuf, String) {
    let dir = temp_dir(tag);
    let src = dir.join(file_name);
    fs::write(&src, source).unwrap();
    let out = Command::new(archx())
        .arg(&src)
        .arg("--emit-ir")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "archx --emit-ir failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    (dir, String::from_utf8_lossy(&out.stdout).to_string())
}

fn compile_error_contains(tag: &str, file_name: &str, source: &str, needle: &str) {
    let dir = temp_dir(tag);
    let src = dir.join(file_name);
    fs::write(&src, source).unwrap();
    let out = Command::new(archx()).arg(&src).arg("--emit-ir").output().unwrap();
    assert!(!out.status.success(), "expected compile failure for {tag}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains(needle),
        "expected `{needle}` in diagnostic, got:\n{stderr}"
    );
    let _ = fs::remove_dir_all(&dir);
}

fn normalise_py_class_repr(text: &str) -> String {
    // Archx `type(x)` prints the bare class name (AX-060 convention); CPython prints
    // `<class '__main__.Name'>`. Normalize CPython's wrapper so behavior comparisons stay
    // about dynamic type identification, not repr syntax.
    let mut out = text.to_string();
    const PREFIX: &str = "<class '__main__.";
    while let Some(i) = out.find(PREFIX) {
        let rest = &out[i + PREFIX.len()..];
        let Some(j) = rest.find("'>") else { break };
        let name = rest[..j].to_string();
        out.replace_range(i..i + PREFIX.len() + j + 2, &name);
    }
    out
}

fn assert_matches_cpython(tag: &str, file_name: &str, source: &str) -> String {
    let Some(python) = python_cmd() else {
        eprintln!("skipping {tag}: no python on PATH");
        return String::new();
    };
    let (dir, exe) = compile_source(tag, file_name, source);
    let src = dir.join(file_name);
    let py = Command::new(&python).arg(&src).output().unwrap();
    assert!(
        py.status.success(),
        "python failed: {}",
        String::from_utf8_lossy(&py.stderr)
    );
    let run = run_exe(&dir, &exe);
    let want = normalise_py_class_repr(&norm(&py.stdout));
    let got = norm(&run.stdout);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(got, want, "stdout diverged from CPython for {tag}");
    got
}

#[test]
fn compat_polymorphism_super_mro_fields_and_dynamic_any_match_cpython() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let source = r#"# archx: dialect=compat, version=1
class Animal:
    def __init__(self, name, sound="..."):
        self.name = name
        self.sound = sound
    def speak(self):
        return self.name + " " + self.sound
    def intro(self):
        return "I am " + self.name + " and I " + self.speak()

class Dog(Animal):
    def __init__(self, name, breed="mutt"):
        super().__init__(name, sound="woof")
        self.breed = breed
    def speak(self):
        return "woof"
    def info(self):
        return super().speak() + " / " + self.breed

class Puppy(Dog):
    def speak(self):
        return super().speak() + "!"

class Cat(Animal):
    def __init__(self, name):
        super().__init__(name)
    def speak(self):
        return "meow"

a: Animal = Dog("Rex", "lab")
print(a.speak(), a.name, a.sound)
d0 = Dog("Rex", "lab")
print(d0.info(), d0.breed)
a.name = "Max"
print(a.intro())
p: Animal = Puppy("Tiny")
print(p.speak(), p.intro())
c: Animal = Cat("Mittens")
print(c.speak(), c.intro())

animals = [Animal("Blob"), Dog("Fido"), Cat("Miso"), Puppy("Bit")]
for x in animals:
    print(x.speak(), x.intro(), x.name,
          isinstance(x, Animal), isinstance(x, Dog), isinstance(x, Cat))

items: list[Animal] = [Animal("A"), Dog("B", "pug"), Cat("C")]
for x in items:
    print(type(x), x.speak())

d = Dog("Rex")
d.breed = "new"
print(d.breed, d is d)
alias = d
alias.name = "Shared"
print(d.name)
"#;
    let out = assert_matches_cpython("compat_inherit", "inherit.archx.lang", source);
    assert!(out.contains("Rex woof / lab"));
    assert!(out.contains("woof! I am Tiny and I woof!"));
}

#[test]
fn compat_boxed_identity_refcount_and_any_containers_match_cpython() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let source = r#"# archx: dialect=compat, version=1
class Node:
    def __init__(self, val):
        self.val = val
    def get(self):
        return self.val

class Doubler(Node):
    def get(self):
        return self.val * 2

class Plain:
    n: int
    def __init__(self, n: int):
        self.n = n
    def bump(self) -> None:
        self.n = self.n + 1

total = 0
for i in range(300):
    n = Doubler(i)
    total += n.get()

arr = [Node(1), Doubler(2), Node(3)]
for k in range(50):
    for n in arr:
        total += n.get()

box: list[any] = []
for i in range(50):
    box.append(Doubler(i))
for k in range(10):
    for v in box:
        total += v.get()

d = {1: Doubler(5), 2: Node(6)}
for k in range(20):
    total += d[1].get() + d[2].get()

p1 = Plain(5)
p2 = p1
p2.bump()
print(total, len(box), p1.n, p2.n, p1 is p2)
"#;
    let out = assert_matches_cpython("compat_rc", "rc.archx.lang", source);
    assert!(out.starts_with("114920 50 6 6 True"));
}

#[test]
fn native_traits_virtual_dispatch_static_devirt_and_struct_path() {
    if !has_clang() {
        eprintln!("skipping: clang not found");
        return;
    }
    let source = r#"# archx: dialect=native, version=1
trait Shape:
    def area(self) -> int
    def label(self) -> str

trait Named:
    fn name(self) -> str

trait Both(Shape, Named):
    pass

class Rect(Both):
    w: int
    h: int
    def __init__(self, w: int, h: int):
        self.w = w
        self.h = h
    def area(self) -> int:
        return self.w * self.h
    def label(self) -> str:
        return "rect"
    def name(self) -> str:
        return "R"

class Square(Rect):
    def __init__(self, s: int):
        super().__init__(s, s)
    def label(self) -> str:
        return "square"

class Circle(Both):
    r: int
    def __init__(self, r: int):
        self.r = r
    def area(self) -> int:
        return 3 * self.r * self.r
    def label(self) -> str:
        return "circle"
    def name(self) -> str:
        return "C"

struct Pair:
    a: int
    b: int

fn total(xs: list[Shape]) -> int:
    sum = 0
    for s in xs:
        sum += s.area()
    return sum

fn one(s: Shape) -> str:
    if isinstance(s, Rect):
        return "is-rect"
    return s.label()

fn main():
    r = Rect(2, 5)
    q = Square(4)
    c = Circle(3)
    print(r.area(), q.area(), c.area())
    xs: list[Shape] = [r, q, c]
    print(total(xs))
    print(one(r), one(q), one(c))
    b: Both = q
    print(b.area(), b.name(), b.label())
    raw: list[any] = [r, c]
    for v in raw:
        print(type(v), isinstance(v, Shape), isinstance(v, Both), isinstance(v, Circle))
    p = Pair(2, 3)
    copy = p
    copy.a = 99
    print(p.a, copy.a, p.b + copy.b)
"#;
    let (dir, ir) = emit_ir("native_traits", "traits.archx.lang", source);
    // Native plain struct remains the fixed value layout with no boxed object type.
    assert!(ir.contains("%ArchxStruct_Pair = type { i64, i64 }"), "{ir}");
    assert!(!ir.contains("%ArchxObj_Pair"), "{ir}");
    // `Shape.area` has two implementations (Rect/Circle) -> vtable indirect call in `total`;
    // `Rect.area` on Square is inherited so `Rect`/`Square` area calls devirtualize directly.
    assert!(ir.contains("@archx_vtable_Rect"), "{ir}");
    assert!(ir.contains("@archx_vtable_Circle"), "{ir}");
    assert!(ir.contains("call fastcc i64 @archx_method"), "{ir}");
    assert!(ir.contains("load ptr, ptr %"), "{ir}");
    // Compile and run the same source to check behavior.
    let src = dir.join("traits.archx.lang");
    let exe = exe_path(&dir, "native_traits");
    let out = Command::new(archx())
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "compile failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = run_exe(&dir, &exe);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(run.status.code(), Some(0), "stderr: {}", norm(&run.stderr));
    assert_eq!(
        norm(&run.stdout),
        "10 16 27\n53\nis-rect is-rect circle\n16 R square\nRect true true false\nCircle true true true\n2 99 6\n"
    );
}

#[test]
fn inheritance_and_trait_diagnostics_are_clear() {
    compile_error_contains(
        "multi_base",
        "multi.archx.lang",
        "# archx: dialect=native, version=1\nclass A:\n    x: int\nclass B:\n    y: int\nclass C(A, B):\n    z: int\nfn main():\n    pass\n",
        "multiple class inheritance",
    );
    compile_error_contains(
        "missing_trait_method",
        "missing.archx.lang",
        "# archx: dialect=native, version=1\ntrait Shape:\n    def area(self) -> int\nclass Dot(Shape):\n    x: int\nfn main():\n    pass\n",
        "implements trait `Shape` but has no method `area`",
    );
    compile_error_contains(
        "override_mismatch",
        "mismatch.archx.lang",
        "# archx: dialect=native, version=1\nclass A:\n    x: int\n    def f(self) -> int:\n        return self.x\nclass B(A):\n    def f(self) -> str:\n        return \"x\"\nfn main():\n    pass\n",
        "does not match the signature of inherited",
    );
    compile_error_contains(
        "trait_ctor",
        "ctor.archx.lang",
        "# archx: dialect=native, version=1\ntrait T:\n    def f(self) -> int\nfn main():\n    t = T()\n",
        "trait `T` cannot be instantiated directly",
    );
    compile_error_contains(
        "boxed_ffi",
        "boxed_ffi.archx.lang",
        "# archx: dialect=native, version=1\ntrait T:\n    def f(self) -> int\nclass A(T):\n    x: int\n    def f(self) -> int:\n        return self.x\n@archx.unsafe(\"test\")\nextern \"C\" fn bad(a: A) -> int\nfn main():\n    pass\n",
        "cannot cross the C ABI",
    );
}
