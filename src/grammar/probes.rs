//! Differential probes for the grammar recognizer and the real parser (AX-113).
//!
//! Each probe states the dialect, source, and whether the parser must accept it. `--grammar-selftest`
//! requires the grammar recognizer and `Parser::parse_program` to agree with that expectation, so a
//! grammar edit that accidentally accepts the wrong dialect or drops established syntax fails CI.

use crate::dialect::Dialect;

pub struct Probe {
    pub name: &'static str,
    pub dialect: Dialect,
    pub source: &'static str,
    pub accept: bool,
}

fn probe(name: &'static str, dialect: Dialect, source: &'static str, accept: bool) -> Probe {
    Probe {
        name,
        dialect,
        source,
        accept,
    }
}

/// All probes, in documentation order.
pub fn probes() -> Vec<Probe> {
    use Dialect::{Compat, Native};
    vec![
        // ---- shared syntax -------------------------------------------------------------
        probe(
            "both_core_constructs",
            Compat,
            "class Box:\n    value: int\n    def get(self) -> int:\n        return self.value\n\nenum Shape:\n    Circle(float)\n    Rect(float, float)\n    Labeled(str, (int, int))\n    Empty\n\ndef area(s: Shape) -> float:\n    match s:\n        case Shape.Circle(r) if r > 0.0:\n            return 3.14 * r * r\n        case Shape.Rect(w, h):\n            return w * h\n        case _:\n            return 0.0\n",
            true,
        ),
        probe(
            "both_core_constructs_native",
            Native,
            "class Box:\n    value: int\n    def get(self) -> int:\n        return self.value\n\nenum Shape:\n    Circle(float)\n    Rect(float, float)\n    Labeled(str, (int, int))\n    Empty\n\ndef area(s: Shape) -> float:\n    match s:\n        case Shape.Circle(r) if r > 0.0:\n            return 3.14 * r * r\n        case Shape.Rect(w, h):\n            return w * h\n        case _:\n            return 0.0\n",
            true,
        ),
        probe(
            "both_soft_keywords_as_names",
            Native,
            "import = 3\nfrom = 4\nmatch = 5\ncase = match\nstep = case\nextern = step\npub = extern\nx = pub + step\n",
            true,
        ),
        probe(
            "both_types_lambda_and_generics",
            Native,
            "def apply[T: (int, float)](f: Fn[[int, str], bool], g: Callable[[int], str], x: T) -> bool:\n    h = lambda (a: int, b: str) -> bool: a > int(b)\n    k = lambda v: v\n    return f(x, g(1))\n",
            true,
        ),
        probe(
            "both_control_flow_and_targets",
            Native,
            "def loops(xs: list[int]) -> int:\n    total = 0\n    for i in 0..10 step 2:\n        total += i\n    else:\n        total += 1\n    for (i, x) in enumerate(xs, 1):\n        total += i\n    a, b = 1, 2\n    a, b = b, a\n    (c, d) = (3, 4)\n    xs[0:2] = [1, 2]\n    del xs[0]\n    while total > 100:\n        break\n    else:\n        total += 2\n    return total\n",
            true,
        ),
        probe(
            "both_let_and_repeat_forms",
            Native,
            "def f() -> int:\n    let (a, b) = (1, 2)\n    let c, d, = 3, 4,\n    let e: int = [0; 4][0]\n    let f: [int] = [1, 2, 3,]\n    x: int = 5\n    return a + b + c + d + e + f[0] + x\n",
            true,
        ),
        probe(
            "both_semicolon_statements",
            Compat,
            "x = 1; y = 2\nprint(x + y)\n",
            true,
        ),
        probe(
            "both_unsafe_marker_decorator",
            Compat,
            "@archx.unsafe(\"kept for the proof obligation\")\ndef f() -> int:\n    return 1\n",
            true,
        ),
        probe(
            "both_class_init_inference",
            Compat,
            "class Point:\n    def __init__(self, x: float, y: float):\n        self.x = x\n        self.y = y\n\n    def norm(self) -> float:\n        return self.x * self.x + self.y * self.y\n",
            true,
        ),
        probe(
            "both_import_forms",
            Compat,
            "import std.math as m\nfrom std.io import stdout as out, read_line\n",
            true,
        ),
        probe(
            "both_pub_constants",
            Native,
            "pub answer: int = 42\npub greeting = \"hi\"\n",
            true,
        ),
        probe(
            "both_match_patterns",
            Compat,
            "def classify(v) -> str:\n    match v:\n        case None:\n            return \"none\"\n        case True | False:\n            return \"bool\"\n        case -1 | 2 | 3.5:\n            return \"num\"\n        case [a, b]:\n            return f\"{a}:{b}\"\n        case (x, y) if x > y:\n            return \"pair\"\n        case Ok(val):\n            return \"ok\"\n        case \"s\":\n            return \"str\"\n        case _:\n            return \"other\"\n",
            true,
        ),

        // ---- compat-only syntax --------------------------------------------------------
        probe(
            "compat_try_full",
            Compat,
            "try:\n    raise ValueError(\"bad\")\nexcept (ValueError, TypeError) as e:\n    pass\nelse:\n    pass\nfinally:\n    pass\n",
            true,
        ),
        probe(
            "native_try_full",
            Native,
            "try:\n    raise ValueError(\"bad\")\nexcept (ValueError, TypeError) as e:\n    pass\nelse:\n    pass\nfinally:\n    pass\n",
            false,
        ),
        probe(
            "compat_try_finally_only",
            Compat,
            "try:\n    pass\nfinally:\n    pass\n",
            true,
        ),
        probe(
            "native_try_finally_only",
            Native,
            "try:\n    pass\nfinally:\n    pass\n",
            false,
        ),
        probe(
            "compat_try_typed_bare_order",
            Compat,
            "try:\n    pass\nexcept ValueError:\n    pass\nexcept:\n    pass\n",
            true,
        ),
        probe(
            "compat_bare_except_not_last",
            Compat,
            "try:\n    pass\nexcept:\n    pass\nexcept ValueError:\n    pass\n",
            false,
        ),
        probe(
            "compat_try_missing_clause",
            Compat,
            "try:\n    pass\n",
            false,
        ),
        probe(
            "compat_try_unknown_exception",
            Compat,
            "try:\n    pass\nexcept NotAnException:\n    pass\n",
            false,
        ),
        probe(
            "compat_raise_bare",
            Compat,
            "raise\n",
            true,
        ),
        probe(
            "native_raise_bare",
            Native,
            "raise\n",
            false,
        ),
        probe(
            "compat_raise_from_rejected",
            Compat,
            "raise ValueError(\"x\") from None\n",
            false,
        ),
        probe(
            "compat_bigint_literal",
            Compat,
            "big = 123456789012345678901234567890\n",
            true,
        ),
        probe(
            "native_bigint_literal",
            Native,
            "big = 123456789012345678901234567890\n",
            false,
        ),
        probe(
            "compat_result_type_rejected",
            Compat,
            "def f() -> Result[int, str]:\n    return Ok(1)\n",
            false,
        ),
        probe(
            "native_result_type_and_try_postfix",
            Native,
            "def f(r: Result[int, str]) -> Result[int, str]:\n    x = r?\n    return Ok(x)\n",
            true,
        ),
        probe(
            "compat_try_postfix_rejected",
            Compat,
            "def f(r):\n    return r?\n",
            false,
        ),
        probe(
            "compat_ptr_rejected",
            Compat,
            "def f(p: ptr) -> int:\n    return 0\n",
            false,
        ),
        probe(
            "native_ptr_cstr",
            Native,
            "def f(p: ptr, s: cstr) -> cstr:\n    return s\n",
            true,
        ),
        probe(
            "compat_safety_decorators_rejected",
            Compat,
            "@archx.unsafe(\"checked by loop\")\n@archx.boundscheck(False)\n@archx.negative_index(False)\n@archx.overflow(assume)\nfn f(xs: list[int]) -> int:\n    return xs[0]\n",
            false,
        ),
        probe(
            "native_safety_decorators",
            Native,
            "@archx.unsafe(\"checked by loop\")\n@archx.boundscheck(False)\n@archx.negative_index(False)\n@archx.overflow(assume)\nfn f(xs: list[int]) -> int:\n    return xs[0]\n",
            true,
        ),
        probe(
            "compat_extern_rejected",
            Compat,
            "@archx.unsafe(\"C signature verified\")\nextern \"C\" fn puts(s: cstr) -> i32\n",
            false,
        ),
        probe(
            "native_extern",
            Native,
            "@archx.unsafe(\"C signature verified\")\nextern \"C\" fn puts(s: cstr) -> i32\n",
            true,
        ),
        probe(
            "native_extern_ownership_and_void",
            Native,
            "@archx.unsafe(\"C signature verified\")\nextern \"C\" fn consume(p: ptr @owned, s: cstr @borrowed, n: int) -> void\n",
            true,
        ),
        probe(
            "both_fn_keyword_in_compat",
            Compat,
            "pub fn add(a: int, b: int = 1) -> int:\n    return a + b\n",
            true,
        ),
        probe(
            "both_def_keyword_in_native",
            Native,
            "def add(a: int, b: int = 1) -> int:\n    return a + b\n",
            true,
        ),

        // ---- syntax rejected in both dialects ------------------------------------------
        probe(
            "both_reject_missing_colon",
            Native,
            "if True\n    pass\n",
            false,
        ),
        probe(
            "both_reject_star_import",
            Compat,
            "from m import *\n",
            false,
        ),
        probe(
            "both_reject_invalid_assignment_target",
            Native,
            "1 + 2 = 3\n",
            false,
        ),
        probe(
            "both_reject_pub_def",
            Compat,
            "pub def f():\n    pass\n",
            false,
        ),
        probe(
            "both_reject_import_in_block",
            Native,
            "def f() -> int:\n    import math\n    return 0\n",
            false,
        ),
        probe(
            "both_reject_empty_enum",
            Native,
            "enum E:\n    pass\n",
            false,
        ),
        probe(
            "both_reject_del_field",
            Native,
            "del obj.x\n",
            false,
        ),
        probe(
            "both_reject_unterminated_string",
            Compat,
            "s = \"unterminated\n",
            false,
        ),
        probe(
            "both_reject_unknown_decorator",
            Native,
            "@archx.magic(False)\nfn f() -> int:\n    return 0\n",
            false,
        ),
    ]
}
