//! Abstract syntax tree (AST) definitions for Archx types, declarations, statements, and expressions.

use crate::diag::Span;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Int,
    /// Compat arbitrary-precision integer (AX-027): an `int` whose value can outgrow `i64`.
    /// Produced by `int ** int` and oversized literals; narrows back to `int` (with an
    /// OverflowError-style trap) at every boundary that needs a machine word.
    BigInt,
    Float,
    Bool,
    Str,
    Void,
    Any,
    Array(Box<Type>),
    Dict(Box<Type>, Box<Type>),
    Set(Box<Type>),
    Tuple(Vec<Type>),
    Optional(Box<Type>),
    /// AX-048: `Result[T, E]` — an unboxed tagged union `{ i1, [N x i64] }` where `true` is
    /// `Ok` and `false` is `Err`. Native-dialect only; `?` propagates the error arm.
    Result {
        ok: Box<Type>,
        err: Box<Type>,
    },
    Struct(String),
    Enum(String),
    GenericInst {
        name: String,
        args: Vec<Type>,
    },
    /// Opaque raw pointer (`ptr`, AX-044). Produced by or handed to `extern "C"` functions;
    /// never dereferenced by the compiler, and carries no ownership.
    Ptr,
    /// NUL-terminated C string (`cstr`, AX-044). Passed to / returned from `extern "C"`
    /// functions as a raw `ptr`; `str` arguments convert to a temporary buffer at the call.
    CStr,
    /// AX-047: an owned exception object (a reference-counted `%ArchxExc*`). Produced by the
    /// built-in exception constructors (`ValueError("...")`), `except ... as e` bindings, and
    /// `raise`; only meaningful inside compat-dialect code.
    Exception,
    /// AX-049: a first-class function value `Fn[(params...), ret]` (native spelling; inferred in
    /// compat). Lowered to a reference-counted closure environment pointer. `ret` is `Void` for
    /// a function that returns no value.
    Fn {
        params: Vec<Type>,
        ret: Box<Type>,
    },
}

impl Type {
    pub fn name(&self) -> String {
        match self {
            Type::Int | Type::BigInt => "int".to_string(),
            Type::Float => "float".to_string(),
            Type::Bool => "bool".to_string(),
            Type::Str => "str".to_string(),
            Type::Ptr => "ptr".to_string(),
            Type::CStr => "cstr".to_string(),
            Type::Exception => "Exception".to_string(),
            Type::Void => "None".to_string(),
            Type::Any => "any".to_string(),
            Type::Array(elem) => format!("list[{}]", elem.name()),
            Type::Dict(k, v) => format!("dict[{}, {}]", k.name(), v.name()),
            Type::Set(elem) => format!("set[{}]", elem.name()),
            Type::Tuple(elems) => format!(
                "tuple[{}]",
                elems.iter().map(|t| t.name()).collect::<Vec<_>>().join(", ")
            ),
            Type::Optional(inner) => format!("{} | None", inner.name()),
            Type::Result { ok, err } => format!("Result[{}, {}]", ok.name(), err.name()),
            Type::Struct(name) | Type::Enum(name) => name.clone(),
            Type::GenericInst { name, args } => format!(
                "{name}[{}]",
                args.iter().map(|t| t.name()).collect::<Vec<_>>().join(", ")
            ),
            Type::Fn { params, ret } => format!(
                "Fn[[{}], {}]",
                params.iter().map(|t| t.name()).collect::<Vec<_>>().join(", "),
                ret.name()
            ),
        }
    }

    pub fn is_array(&self) -> bool {
        matches!(self, Type::Array(_))
    }

    pub fn is_hashable_key(&self) -> bool {
        matches!(self, Type::Int | Type::BigInt | Type::Bool | Type::Str | Type::Any)
    }
}

#[derive(Debug, Clone)]
pub struct Program {
    /// The dialect this module declared, and how it was chosen. Later passes read this instead of
    /// inferring a contract from syntax.
    pub dialect: crate::dialect::DialectSpec,
    /// `import` / `from ... import` declarations, in source order (AX-030). The resolver
    /// (`src/resolve.rs`) turns these into the module graph before codegen runs; codegen itself
    /// only ever sees a program whose imports were resolved (or empty).
    pub imports: Vec<ImportDecl>,
    pub structs: Vec<StructDef>,
    /// AX-052: `trait`/`protocol` interface declarations. A trait carries method signatures
    /// only; classes and structs declare implementations through their base list.
    pub traits: Vec<TraitDef>,
    pub enums: Vec<EnumDef>,
    pub funcs: Vec<Func>,
    /// AX-044: `extern "C" fn ...` declarations. They have no body; codegen registers their
    /// signatures with the C calling convention and emits a plain `declare` for each.
    pub externs: Vec<ExternDecl>,
    /// Module-level `CONST: int = 3` bindings: compile-time constants readable from every
    /// function, compiled to SSA immediates with no global storage.
    pub consts: Vec<GlobalConst>,
}

/// One `@archx.unsafe("reason") extern "C" fn name(params) -> ret` declaration (AX-044).
/// The marker is mandatory (`E0803`) and the construct is native-only (`E0801`).
#[derive(Debug, Clone)]
pub struct ExternDecl {
    pub name: String,
    pub params: Vec<Param>,
    pub ret: Option<Type>,
    /// Per-parameter ownership annotation: `true` for `@owned`, `false` for borrowed (default).
    /// Borrowed `str` arguments to `cstr` parameters are converted to a temporary buffer that is
    /// freed after the call; `@owned` transfers that buffer to the C function instead.
    pub param_owned: Vec<bool>,
    pub safety: SafetyOptOuts,
    pub span: Span,
}

/// One top-level import declaration (AX-030).
///
/// Three spellings, matching Python:
/// - `import a.b` — binds `a` (the top segment) as the module alias
/// - `import a.b as x` — binds `x`
/// - `from a.b import f, g as h` — binds `f` and `h` to members of `a.b`
#[derive(Debug, Clone)]
pub struct ImportDecl {
    /// The dotted module path as written: `a.b.c` is `["a", "b", "c"]`.
    pub path: Vec<String>,
    /// The `as` alias of a plain `import`; always `None` for a `from` import.
    pub alias: Option<String>,
    /// `Some(names)` for `from m import ...`, `None` for plain `import m`.
    pub names: Option<Vec<ImportName>>,
    pub span: Span,
}

/// One name in a `from m import name [as alias]` list.
#[derive(Debug, Clone)]
pub struct ImportName {
    pub name: String,
    pub alias: Option<String>,
    pub span: Span,
}

/// One module-level binding. Only initializers that fold to a literal (or a literal container of
/// literals) are accepted, which keeps the value free of runtime storage and drops.
#[derive(Debug, Clone)]
pub struct GlobalConst {
    pub name: String,
    pub ty: Option<Type>,
    pub value: Expr,
    /// `pub X = ...` exports the constant to other modules (AX-031); anything without `pub`
    /// is private to its own module.
    pub is_pub: bool,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct EnumDef {
    pub name: String,
    pub variants: Vec<EnumVariant>,
    /// `pub enum` exports the type to other modules (AX-031); private by default.
    pub is_pub: bool,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct EnumVariant {
    pub name: String,
    pub fields: Vec<Type>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct StructDef {
    pub name: String,
    pub type_params: Vec<String>,
    pub fields: Vec<Param>,
    pub methods: Vec<Func>,
    /// AX-052: base list `class B(A)` / `class C(A, Shape)` / `struct S(Shape)`.
    /// A trait name implements that interface; at most one non-trait name is the class base.
    pub bases: Vec<String>,
    /// True when declared with the `class` keyword (compat reference semantics) rather than
    /// `struct` (native value layout). Native `class` declarations without bases keep the
    /// existing value representation; trait/inheritance participation boxes either spelling.
    pub is_class: bool,
    /// `pub class`/`pub struct` exports the type (and with it, its methods) to other modules
    /// (AX-031); private by default.
    pub is_pub: bool,
    pub span: Span,
}

/// AX-052: one `trait Name:` or `protocol Name:` interface declaration. Traits are pure
/// interfaces: methods are signatures without bodies, and implementing types must provide them.
#[derive(Debug, Clone)]
pub struct TraitDef {
    pub name: String,
    /// Traits this trait extends (their methods are also required of implementers).
    pub bases: Vec<String>,
    pub methods: Vec<TraitMethod>,
    pub is_pub: bool,
    pub span: Span,
}

/// One required method signature of a trait. `params` excludes the implicit `self` parameter.
#[derive(Debug, Clone)]
pub struct TraitMethod {
    pub name: String,
    pub params: Vec<Param>,
    pub ret: Option<Type>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Func {
    pub name: String,
    pub type_params: Vec<String>,
    pub params: Vec<Param>,
    pub ret: Option<Type>,
    pub body: Vec<Stmt>,
    /// `global name` declarations: names in this list resolve to the module-level `consts`
    /// binding instead of a local variable.
    pub globals: Vec<String>,
    /// The defining contract of this function (AX-015).
    ///
    /// Compat-module functions are Pythonic: dynamic dispatch, boxed `Any` arguments, defaults
    /// and `None` results. Native-module functions are statically typed, explicit locals, static
    /// dispatch. Both `def`/`func` and `fn` parse in either dialect today; the keyword documents
    /// intent and the module's dialect resolves the ABI (AX-015, partial / B1 deferred:
    /// a full per-keyword semantic split and an Any-typed compat wrapper remain future work; the
    /// interim contract is pinned by `ax015_module_dialect_resolves_def_fn_abi_interim_contract`). `pub fn` marks the
    /// symbol as the module's exported interface (AX-031); cross-module callers use the shared
    /// value ABI, which is ABI-compatible for concrete signatures, while `pub def` is rejected
    /// because the export modifier has one spelling.
    pub abi: FuncAbi,
    /// `pub fn` marks the symbol for export to other modules (AX-031): it gets external linkage
    /// and a module-qualified ABI name, while a private function stays `internal` and is
    /// unreachable from another module. On a method this records the spelling but visibility is
    /// governed by the enclosing `pub class`/`pub struct`.
    pub is_pub: bool,
    /// True only on the `main` the parser synthesizes from top-level script statements. A
    /// user-written `def main()` keeps `false` — the distinction matters when a module becomes
    /// a dependency: script statements are module *initialization* (they run at startup), while
    /// a function that happens to be named `main` is just a function (AX-033).
    pub is_script_main: bool,
    /// Explicit safety opt-outs declared by `@archx.*` decorators (AX-022). All `None` means the
    /// full default contract: bounds-checked indexing, negative-index wraparound, trapping
    /// arithmetic.
    pub safety: SafetyOptOuts,
    pub span: Span,
}

/// The explicit safety opt-outs a function declared through decorators (AX-022).
///
/// Every opt-out requires the `@archx.unsafe("proof")` marker on the same function, and the proof
/// text is recorded in the build manifest: an opt-out is a signed claim by the programmer, and the
/// claim must be auditable from the artifact. The compat dialect rejects all of them (E0802) — a
/// compat module promises CPython semantics, where none of these checks are optional.
///
/// The fields store the decorator span so diagnostics and the manifest can point at the source.
#[derive(Debug, Clone, Default)]
pub struct SafetyOptOuts {
    /// `@archx.boundscheck(False)`: omit the runtime index-in-range test. A violated assumption
    /// reads or writes outside the allocation (never LLVM poison: the GEP stays non-inbounds).
    pub boundscheck_off: Option<Span>,
    /// `@archx.negative_index(False)`: treat every index as-is instead of adding `len` to
    /// negative values (`xs[-1]` no longer means the last element).
    pub negative_index_off: Option<Span>,
    /// `@archx.overflow(assume)`: arithmetic emits plain `add`/`sub`/`mul` with **no** `nsw`
    /// flag — a violated assumption wraps two's-complement (defined), it is never poison.
    pub overflow_assume: Option<Span>,
    /// `@archx.unsafe("reason")`: the required marker and proof obligation. Empty when no
    /// opt-out is declared; the parser rejects opt-outs without it (E0803).
    pub unsafe_proof: Option<(String, Span)>,
}

impl SafetyOptOuts {
    /// True when no opt-out is declared — the overwhelmingly common case.
    pub fn is_default(&self) -> bool {
        self.boundscheck_off.is_none()
            && self.negative_index_off.is_none()
            && self.overflow_assume.is_none()
    }
}

/// Which dialect contract a function was defined under (AX-015). Modules are single-dialect
/// today, so this currently mirrors the module dialect; keeping it per-function is the hook for a
/// future full per-keyword split and dual-ABI wrapper.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FuncAbi {
    /// Pythonic call semantics: dynamic dispatch, boxed arguments, `None` results.
    Compat,
    /// Statically typed, explicit locals, static dispatch. `pub` exports the native symbol to
    /// other modules under its stable module-qualified ABI name.
    #[default]
    Native,
}


/// Role of one parameter in a Pythonic function signature (AX-054).
///
/// `Normal` parameters are positional-or-keyword. `VarArgs` (`*args`) collects surplus positional
/// arguments; `KwOnly` parameters follow a bare `*` or `*args` and accept only keywords; `KwArgs`
/// (`**kwargs`) collects surplus keywords. Struct fields, methods, extern declarations and lambdas
/// only use `Normal`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ParamKind {
    #[default]
    Normal,
    KwOnly,
    VarArgs,
    KwArgs,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub ty: Type,
    /// `def f(a: int, b: int = 3)` — the default is applied at the call site when the argument is
    /// omitted, exactly like Python's.
    pub default: Option<Expr>,
    pub kind: ParamKind,
}

/// Where a node came from and which contract it is written against (AX-013).
///
/// Today a module is parsed under exactly one dialect, so within one tree the tag is uniform. The
/// point of carrying it per node instead of reading `program.dialect` in codegen is the dual-ABI
/// `pub fn` work (AX-015): a compat module will contain *synthesized* native-dialect wrapper bodies,
/// and a pass that tags the node at creation never has to guess which contract a node is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeOrigin {
    pub dialect: crate::dialect::Dialect,
    pub span: Span,
}

impl NodeOrigin {
    pub fn new(dialect: crate::dialect::Dialect, span: Span) -> Self {
        Self { dialect, span }
    }
}

#[derive(Debug, Clone)]
pub struct Stmt {
    pub kind: StmtKind,
    pub origin: NodeOrigin,
}

// `Deref` keeps the hundreds of existing `stmt.span` / `expr.span` reads working: field access
// auto-derefs to `origin.span`. New code should prefer `origin` and read `origin.dialect` when the
// contract matters.
impl std::ops::Deref for Stmt {
    type Target = NodeOrigin;
    fn deref(&self) -> &NodeOrigin {
        &self.origin
    }
}

impl std::ops::DerefMut for Stmt {
    fn deref_mut(&mut self) -> &mut NodeOrigin {
        &mut self.origin
    }
}



#[derive(Debug, Clone)]
pub enum AssignTarget {
    Var(String),
    Index {
        target: Box<Expr>,
        index: Box<Expr>,
    },
    Field {
        target: Box<Expr>,
        field: String,
    },
    /// `xs[a:b] = ys` — replace the slice with the elements of `ys` (AX-026).
    Slice {
        target: Box<Expr>,
        start: Option<Box<Expr>>,
        stop: Option<Box<Expr>>,
        step: Option<Box<Expr>>,
    },
}

#[derive(Debug, Clone)]
pub enum StmtKind {
    Let {
        name: String,
        ty: Option<Type>,
        value: Expr,
    },
    /// AX-050: a nested `def`/`fn` statement inside a function body. The parser keeps it as a
    /// declaration so the generics/lambda pass can lift it to a closure body with leading capture
    /// parameters; codegen never sees this node.
    LocalFunc(Box<Func>),
    Assign {
        target: AssignTarget,
        op: Option<BinOp>,
        value: Expr,
    },
    Return(Option<Expr>),
    Expr(Expr),
    If {
        cond: Expr,
        then_body: Vec<Stmt>,
        else_body: Option<Vec<Stmt>>,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
        /// `while ...: ... else: ...` — runs only when the loop finished without `break` (AX-026).
        else_body: Option<Vec<Stmt>>,
    },
    For {
        var: String,
        start: Expr,
        end: Expr,
        step: Option<Expr>,
        body: Vec<Stmt>,
        /// `for i in 0..n: ... else: ...` — runs only when the loop was not exited by `break`.
        else_body: Option<Vec<Stmt>>,
    },
    ForEach {
        var: String,
        iter: Expr,
        body: Vec<Stmt>,
        /// `for ...: ... else: ...` — runs only when the loop was not exited by `break`.
        else_body: Option<Vec<Stmt>>,
    },
    ForEnumerate {
        idx_var: String,
        elem_var: String,
        iter: Expr,
        start: Option<Expr>,
        body: Vec<Stmt>,
        /// `for ...: ... else: ...` - runs only when the loop was not exited by `break`.
        else_body: Option<Vec<Stmt>>,
    },
    ForDictItems {
        key_var: String,
        val_var: String,
        dict: Expr,
        body: Vec<Stmt>,
        /// `for ...: ... else: ...` - runs only when the loop was not exited by `break`.
        else_body: Option<Vec<Stmt>>,
    },
    ForZip {
        vars: Vec<String>,
        iters: Vec<Expr>,
        body: Vec<Stmt>,
        /// `for ...: ... else: ...` - runs only when the loop was not exited by `break`.
        else_body: Option<Vec<Stmt>>,
    },
    ForTupleUnpack {
        vars: Vec<String>,
        iter: Expr,
        body: Vec<Stmt>,
        /// `for ...: ... else: ...` - runs only when the loop was not exited by `break`.
        else_body: Option<Vec<Stmt>>,
    },
    TupleAssign {
        targets: Vec<String>,
        value: Expr,
    },
    Match {
        subject: Expr,
        cases: Vec<MatchCase>,
    },
    Region {
        body: Vec<Stmt>,
    },
    Assert {
        cond: Expr,
        msg: Option<Expr>,
    },
    /// `del x` — drop the value and forget the binding; a later use reports `undefined variable`
    /// the way Python raises `UnboundLocalError`.
    Del {
        name: String,
    },
    /// `del xs[i]` / `del d[k]` — remove one element from a list or entry from a dict (AX-026).
    DelIndex {
        target: Box<Expr>,
        index: Box<Expr>,
    },
    /// `global NAME` — resolve `NAME` against the module-level constants rather than a local.
    Global {
        names: Vec<String>,
    },
    /// `try:` / `except ...:` / `else:` / `finally:` — compat-dialect exception handling
    /// (AX-047). Codegen lowers these to explicit cleanup/handler control flow; native modules
    /// reject the syntax with `E0801` and keep trapping semantics.
    Try {
        body: Vec<Stmt>,
        handlers: Vec<ExceptHandler>,
        else_body: Option<Vec<Stmt>>,
        finally_body: Option<Vec<Stmt>>,
    },
    /// `raise [Expr]` — bare re-raise when the expression is absent (AX-047).
    Raise {
        exc: Option<Expr>,
    },
    Pass,
    Break,
    Continue,
}

/// One `except [types] [as name]:` clause of a `try` statement (AX-047).
#[derive(Debug, Clone)]
pub struct ExceptHandler {
    /// Exception class names to match, in source order; empty means a bare `except:` that
    /// catches everything.
    pub types: Vec<String>,
    /// `as e` binding; the bound exception is visible only inside the handler body.
    pub name: Option<String>,
    pub body: Vec<Stmt>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct MatchCase {
    pub pattern: Pattern,
    pub guard: Option<Expr>,
    pub body: Vec<Stmt>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum Pattern {
    Wildcard(Span),
    Bind(String, Span),
    Int(i64, Span),
    Float(f64, Span),
    Bool(bool, Span),
    Str(String, Span),
    NonePat(Span),
    Tuple(Vec<Pattern>, Span),
    Or(Vec<Pattern>, Span),
    EnumVariant {
        enum_name: String,
        variant: String,
        args: Vec<Pattern>,
        span: Span,
    },
}

impl Pattern {
    pub fn span(&self) -> Span {
        match self {
            Pattern::Wildcard(s)
            | Pattern::Bind(_, s)
            | Pattern::Int(_, s)
            | Pattern::Float(_, s)
            | Pattern::Bool(_, s)
            | Pattern::Str(_, s)
            | Pattern::NonePat(s)
            | Pattern::Tuple(_, s)
            | Pattern::Or(_, s)
            | Pattern::EnumVariant { span: s, .. } => *s,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FStrConv {
    /// `!s` — `str(value)`.
    Str,
    /// `!r` — `repr(value)`.
    Repr,
    /// `!a` — `ascii(value)` (ASCII-only repr).
    Ascii,
}

/// One piece of a format specification: literal text or a nested replacement-field expression
/// (`f"{x:>{width}}"`).
#[derive(Debug, Clone)]
pub enum FStrSpecPart {
    Lit(String),
    Expr(Expr),
}

#[derive(Debug, Clone)]
pub enum FStrPart {
    Lit(String),
    /// `{expr}` with default formatting.
    Expr(Expr),
    /// A replacement field with an explicit conversion, format spec, or debug `=` marker.
    Formatted {
        expr: Expr,
        conversion: Option<FStrConv>,
        /// Parsed format specification after the top-level `:`; `Some(vec![])` distinguishes
        /// `{expr:}` from `{expr}`.
        spec: Option<Vec<FStrSpecPart>>,
        /// For `{expr=}` debug fields: exact source text through `=` and following whitespace.
        debug: Option<String>,
    },
}

#[derive(Debug, Clone)]
pub struct Expr {
    pub kind: ExprKind,
    pub origin: NodeOrigin,
}

impl std::ops::Deref for Expr {
    type Target = NodeOrigin;
    fn deref(&self) -> &NodeOrigin {
        &self.origin
    }
}

impl std::ops::DerefMut for Expr {
    fn deref_mut(&mut self) -> &mut NodeOrigin {
        &mut self.origin
    }
}



#[derive(Debug, Clone)]
pub struct CompClause {
    pub vars: Vec<String>,
    pub iter: Expr,
    pub conds: Vec<Expr>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum ExprKind {
    Int(i64),
    /// Decimal text of a compat int literal that does not fit `i64` (AX-027).
    BigInt(String),
    Float(f64),
    Bool(bool),
    NoneLit,
    Str(String),
    FString(Vec<FStrPart>),
    Var(String),
    ArrayLit(Vec<Expr>),
    ArrayRepeat {
        value: Box<Expr>,
        count: Box<Expr>,
        /// Python `*` repetition returns `[]` for negative counts; the explicit
        /// `[value; n]` constructor instead retains checked native allocation semantics.
        python_repetition: bool,
    },
    DictLit(Vec<(Expr, Expr)>),
    SetLit(Vec<Expr>),
    TupleLit(Vec<Expr>),
    ListComp {
        elt: Box<Expr>,
        clauses: Vec<CompClause>,
    },
    DictComp {
        key: Box<Expr>,
        val: Box<Expr>,
        clauses: Vec<CompClause>,
    },
    SetComp {
        elt: Box<Expr>,
        clauses: Vec<CompClause>,
    },
    GenExpr {
        elt: Box<Expr>,
        clauses: Vec<CompClause>,
    },
    Lambda {
        params: Vec<Param>,
        body: Box<Expr>,
    },
    /// AX-049: a lowered closure value. `func` names the lifted closure body (called with the
    /// captures followed by the user arguments); the capture expressions are evaluated once at
    /// closure creation time and stored in the closure environment. This node is produced by the
    /// generics/lambda pass and consumed by codegen; surface syntax never names it directly.
    Closure {
        func: String,
        captures: Vec<Expr>,
        capture_types: Vec<Type>,
        /// AX-050 compat: per-capture flag selecting shared heap-cell storage (for variables the
        /// enclosing function may reassign, preserving CPython late binding) instead of a
        /// by-value snapshot field. False everywhere in native and for immutable captures.
        capture_cells: Vec<bool>,
        params: Vec<Type>,
        ret: Type,
        /// AX-050: the lifted body takes its own closure environment pointer as the first leading
        /// parameter (named after the nested `def`), enabling self-recursion without an
        /// environment self-cycle.
        self_param: bool,
    },
    /// AX-048: postfix `?` on a `Result[T, E]` expression — unwraps `Ok(v)` to `v` or returns
    /// the `Err(e)` value from the enclosing `Result`-returning function.
    Try {
        expr: Box<Expr>,
    },
    /// A chained comparison (`a < b < c`). Python evaluates each operand once and short-circuits.
    CompareChain(Vec<(Box<Expr>, BinOp)>),
    /// `"fmt" % args` — Python's printf-style formatting. Only a literal template is supported;
    /// the right-hand side is a single value or a tuple of values.
    PercentFormat {
        template: String,
        args: Box<Expr>,
    },
    Index {
        target: Box<Expr>,
        index: Box<Expr>,
    },
    Slice {
        target: Box<Expr>,
        start: Option<Box<Expr>>,
        stop: Option<Box<Expr>>,
        step: Option<Box<Expr>>,
    },
    Field {
        target: Box<Expr>,
        field: String,
    },
    MethodCall {
        target: Box<Expr>,
        method: String,
        args: Vec<Expr>,
    },
    MethodCallKw {
        target: Box<Expr>,
        method: String,
        pos_args: Vec<Expr>,
        kw_args: Vec<(String, Expr, Span)>,
    },
    Call {
        name: String,
        args: Vec<Expr>,
    },
    CallKw {
        name: String,
        pos_args: Vec<Expr>,
        kw_args: Vec<(String, Expr, Span)>,
    },
    CallGeneric {
        name: String,
        type_args: Vec<Type>,
        pos_args: Vec<Expr>,
        kw_args: Vec<(String, Expr, Span)>,
    },
    CallExpr {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },
    /// AX-054: `*expr` inside a call argument list (`f(*xs)`). Only the call binder consumes this
    /// node; evaluating it as an ordinary expression is a syntax error (it is never emitted
    /// outside a call `args` vector).
    Starred(Box<Expr>),
    IfExpr {
        then_expr: Box<Expr>,
        cond: Box<Expr>,
        else_expr: Box<Expr>,
    },
    Binary {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    Unary {
        op: UnOp,
        expr: Box<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Pow,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
    In,
    NotIn,
    And,
    Or,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

impl BinOp {
    pub fn symbol(&self) -> &'static str {
        match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::FloorDiv => "//",
            BinOp::Mod => "%",
            BinOp::Pow => "**",
            BinOp::Eq => "==",
            BinOp::Ne => "!=",
            BinOp::Lt => "<",
            BinOp::Gt => ">",
            BinOp::Le => "<=",
            BinOp::Ge => ">=",
            BinOp::In => "in",
            BinOp::NotIn => "not in",
            BinOp::And => "and",
            BinOp::Or => "or",
            BinOp::BitAnd => "&",
            BinOp::BitOr => "|",
            BinOp::BitXor => "^",
            BinOp::Shl => "<<",
            BinOp::Shr => ">>",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
    BitNot,
}

/// AX-051: synthetic call names the parser uses to represent `yield` / `yield from` without
/// adding new AST expression variants. The `$` prefix cannot be spelled by a user identifier,
/// so these nodes can never collide with a real function call. Codegen intercepts them in
/// `gen_call` and lowers them to LLVM coroutine suspend points.
pub const YIELD_CALL: &str = "$archx_yield";
pub const YIELD_FROM_CALL: &str = "$archx_yield_from";

fn expr_is_yield(expr: &Expr) -> bool {
    matches!(
        &expr.kind,
        ExprKind::Call { name, .. } if name == YIELD_CALL || name == YIELD_FROM_CALL
    )
}

/// True when `expr` contains a `yield` / `yield from` at the current function level. Nested
/// lambda bodies and closure nodes are not descended into: they are separate functions.
pub fn expr_contains_yield(expr: &Expr) -> bool {
    if expr_is_yield(expr) {
        return true;
    }
    match &expr.kind {
        ExprKind::Int(_)
        | ExprKind::BigInt(_)
        | ExprKind::Float(_)
        | ExprKind::Bool(_)
        | ExprKind::NoneLit
        | ExprKind::Str(_)
        | ExprKind::Var(_) => false,
        ExprKind::FString(parts) => parts.iter().any(|p| match p {
            FStrPart::Lit(_) => false,
            FStrPart::Expr(e) => expr_contains_yield(e),
            FStrPart::Formatted { expr, spec, .. } => {
                expr_contains_yield(expr)
                    || spec.as_ref().is_some_and(|sp| {
                        sp.iter().any(|part| match part {
                            FStrSpecPart::Lit(_) => false,
                            FStrSpecPart::Expr(e) => expr_contains_yield(e),
                        })
                    })
            }
        }),
        ExprKind::ArrayLit(es) | ExprKind::SetLit(es) | ExprKind::TupleLit(es) => {
            es.iter().any(expr_contains_yield)
        }
        ExprKind::ArrayRepeat { value, count, .. } => {
            expr_contains_yield(value) || expr_contains_yield(count)
        }
        ExprKind::DictLit(pairs) => pairs
            .iter()
            .any(|(k, v)| expr_contains_yield(k) || expr_contains_yield(v)),
        ExprKind::ListComp { elt, clauses } | ExprKind::SetComp { elt, clauses } => {
            expr_contains_yield(elt) || comp_contains_yield(clauses)
        }
        ExprKind::DictComp { key, val, clauses } => {
            expr_contains_yield(key)
                || expr_contains_yield(val)
                || comp_contains_yield(clauses)
        }
        ExprKind::GenExpr { elt, clauses } => {
            expr_contains_yield(elt) || comp_contains_yield(clauses)
        }
        ExprKind::Lambda { .. } => false,
        ExprKind::Closure { captures, .. } => captures.iter().any(expr_contains_yield),
        ExprKind::Try { expr } => expr_contains_yield(expr),
        ExprKind::CompareChain(ops) => ops.iter().any(|(e, _)| expr_contains_yield(e)),
        ExprKind::PercentFormat { args, .. } => expr_contains_yield(args),
        ExprKind::Index { target, index } => {
            expr_contains_yield(target) || expr_contains_yield(index)
        }
        ExprKind::Slice {
            target,
            start,
            stop,
            step,
        } => {
            expr_contains_yield(target)
                || start.as_deref().is_some_and(expr_contains_yield)
                || stop.as_deref().is_some_and(expr_contains_yield)
                || step.as_deref().is_some_and(expr_contains_yield)
        }
        ExprKind::Field { target, .. } => expr_contains_yield(target),
        ExprKind::MethodCall { target, args, .. } => {
            expr_contains_yield(target) || args.iter().any(expr_contains_yield)
        }
        ExprKind::MethodCallKw {
            target,
            pos_args,
            kw_args,
            ..
        } => {
            expr_contains_yield(target)
                || pos_args.iter().any(expr_contains_yield)
                || kw_args.iter().any(|(_, v, _)| expr_contains_yield(v))
        }
        ExprKind::Call { args, .. } => args.iter().any(expr_contains_yield),
        ExprKind::CallKw {
            pos_args, kw_args, ..
        } => {
            pos_args.iter().any(expr_contains_yield)
                || kw_args.iter().any(|(_, v, _)| expr_contains_yield(v))
        }
        ExprKind::CallGeneric {
            pos_args, kw_args, ..
        } => {
            pos_args.iter().any(expr_contains_yield)
                || kw_args.iter().any(|(_, v, _)| expr_contains_yield(v))
        }
        ExprKind::CallExpr { callee, args } => {
            expr_contains_yield(callee) || args.iter().any(expr_contains_yield)
        }
        ExprKind::Starred(inner) => expr_contains_yield(inner),
        ExprKind::IfExpr {
            then_expr,
            cond,
            else_expr,
        } => {
            expr_contains_yield(then_expr)
                || expr_contains_yield(cond)
                || expr_contains_yield(else_expr)
        }
        ExprKind::Binary { lhs, rhs, .. } => {
            expr_contains_yield(lhs) || expr_contains_yield(rhs)
        }
        ExprKind::Unary { expr, .. } => expr_contains_yield(expr),
    }
}

fn comp_contains_yield(clauses: &[CompClause]) -> bool {
    clauses
        .iter()
        .any(|c| expr_contains_yield(&c.iter) || c.conds.iter().any(expr_contains_yield))
}

/// True when `stmts` contain a `yield` / `yield from` directly in this function (nested
/// `def`/`fn` declarations are separate functions and are skipped).
pub fn stmts_contain_yield(stmts: &[Stmt]) -> bool {
    for s in stmts {
        let hit = match &s.kind {
            StmtKind::Let { value, .. } => expr_contains_yield(value),
            StmtKind::LocalFunc(_) => false,
            StmtKind::Assign { target, value, .. } => {
                expr_contains_yield(value)
                    || match target {
                        AssignTarget::Var(_) => false,
                        AssignTarget::Index { target, index } => {
                            expr_contains_yield(target) || expr_contains_yield(index)
                        }
                        AssignTarget::Field { target, .. } => expr_contains_yield(target),
                        AssignTarget::Slice {
                            target,
                            start,
                            stop,
                            step,
                        } => {
                            expr_contains_yield(target)
                                || start.as_deref().is_some_and(expr_contains_yield)
                                || stop.as_deref().is_some_and(expr_contains_yield)
                                || step.as_deref().is_some_and(expr_contains_yield)
                        }
                    }
            }
            StmtKind::Return(v) => v.as_ref().is_some_and(expr_contains_yield),
            StmtKind::Expr(e) => expr_contains_yield(e),
            StmtKind::If {
                cond,
                then_body,
                else_body,
            } => {
                expr_contains_yield(cond)
                    || stmts_contain_yield(then_body)
                    || else_body.as_ref().is_some_and(|b| stmts_contain_yield(b))
            }
            StmtKind::While {
                cond,
                body,
                else_body,
            } => {
                expr_contains_yield(cond)
                    || stmts_contain_yield(body)
                    || else_body.as_ref().is_some_and(|b| stmts_contain_yield(b))
            }
            StmtKind::For {
                start,
                end,
                step,
                body,
                else_body,
                ..
            } => {
                expr_contains_yield(start)
                    || expr_contains_yield(end)
                    || step.as_ref().is_some_and(expr_contains_yield)
                    || stmts_contain_yield(body)
                    || else_body.as_ref().is_some_and(|b| stmts_contain_yield(b))
            }
            StmtKind::ForEach {
                iter,
                body,
                else_body,
                ..
            } => {
                expr_contains_yield(iter)
                    || stmts_contain_yield(body)
                    || else_body.as_ref().is_some_and(|b| stmts_contain_yield(b))
            }
            StmtKind::ForEnumerate {
                iter,
                start,
                body,
                else_body,
                ..
            } => {
                expr_contains_yield(iter)
                    || start.as_ref().is_some_and(expr_contains_yield)
                    || stmts_contain_yield(body)
                    || else_body.as_ref().is_some_and(|b| stmts_contain_yield(b))
            }
            StmtKind::ForDictItems {
                dict,
                body,
                else_body,
                ..
            } => {
                expr_contains_yield(dict)
                    || stmts_contain_yield(body)
                    || else_body.as_ref().is_some_and(|b| stmts_contain_yield(b))
            }
            StmtKind::ForZip {
                iters,
                body,
                else_body,
                ..
            } => {
                iters.iter().any(expr_contains_yield)
                    || stmts_contain_yield(body)
                    || else_body.as_ref().is_some_and(|b| stmts_contain_yield(b))
            }
            StmtKind::ForTupleUnpack {
                iter,
                body,
                else_body,
                ..
            } => {
                expr_contains_yield(iter)
                    || stmts_contain_yield(body)
                    || else_body.as_ref().is_some_and(|b| stmts_contain_yield(b))
            }
            StmtKind::TupleAssign { value, .. } => expr_contains_yield(value),
            StmtKind::Match { subject, cases } => {
                expr_contains_yield(subject)
                    || cases.iter().any(|c| {
                        c.guard.as_ref().is_some_and(expr_contains_yield)
                            || stmts_contain_yield(&c.body)
                    })
            }
            StmtKind::Region { body } => stmts_contain_yield(body),
            StmtKind::Assert { cond, msg } => {
                expr_contains_yield(cond) || msg.as_ref().is_some_and(expr_contains_yield)
            }
            StmtKind::Del { .. } | StmtKind::Global { .. } | StmtKind::Pass
            | StmtKind::Break | StmtKind::Continue => false,
            StmtKind::DelIndex { target, index } => {
                expr_contains_yield(target) || expr_contains_yield(index)
            }
            StmtKind::Try {
                body,
                handlers,
                else_body,
                finally_body,
            } => {
                stmts_contain_yield(body)
                    || handlers.iter().any(|h| stmts_contain_yield(&h.body))
                    || else_body.as_ref().is_some_and(|b| stmts_contain_yield(b))
                    || finally_body.as_ref().is_some_and(|b| stmts_contain_yield(b))
            }
            StmtKind::Raise { exc } => exc.as_ref().is_some_and(expr_contains_yield),
        };
        if hit {
            return true;
        }
    }
    false
}
