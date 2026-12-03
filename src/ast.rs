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
    Struct(String),
    Enum(String),
    GenericInst {
        name: String,
        args: Vec<Type>,
    },
}

impl Type {
    pub fn name(&self) -> String {
        match self {
            Type::Int | Type::BigInt => "int".to_string(),
            Type::Float => "float".to_string(),
            Type::Bool => "bool".to_string(),
            Type::Str => "str".to_string(),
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
            Type::Struct(name) | Type::Enum(name) => name.clone(),
            Type::GenericInst { name, args } => format!(
                "{name}[{}]",
                args.iter().map(|t| t.name()).collect::<Vec<_>>().join(", ")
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
    pub enums: Vec<EnumDef>,
    pub funcs: Vec<Func>,
    /// Module-level `CONST: int = 3` bindings: compile-time constants readable from every
    /// function, compiled to SSA immediates with no global storage.
    pub consts: Vec<GlobalConst>,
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
    /// `pub class`/`pub struct` exports the type (and with it, its methods) to other modules
    /// (AX-031); private by default.
    pub is_pub: bool,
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
    /// and `None` results — declared with `def`. Native-module functions are statically typed,
    /// declared with `fn` (or `pub fn`, which also exports a compat-callable wrapper for the
    /// eventual multi-module build). `def` in a native module is rejected with `E0801`: an
    /// untyped function is indistinguishable from the compat ABI, so the parser requires the
    /// native keyword instead of guessing.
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
/// today, so this currently mirrors the module dialect, but keeping it per-function is what lets
/// `pub fn` grow a dual ABI (a native symbol plus a compat wrapper) once the module graph lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FuncAbi {
    /// Pythonic call semantics: dynamic dispatch, boxed arguments, `None` results.
    Compat,
    /// Statically typed, explicit locals, static dispatch. `pub` exports the native symbol and
    /// (with the module graph) a compat wrapper.
    #[default]
    Native,
}


#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub ty: Type,
    /// `def f(a: int, b: int = 3)` — the default is applied at the call site when the argument is
    /// omitted, exactly like Python's.
    pub default: Option<Expr>,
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
    },
    ForDictItems {
        key_var: String,
        val_var: String,
        dict: Expr,
        body: Vec<Stmt>,
    },
    ForZip {
        vars: Vec<String>,
        iters: Vec<Expr>,
        body: Vec<Stmt>,
    },
    ForTupleUnpack {
        vars: Vec<String>,
        iter: Expr,
        body: Vec<Stmt>,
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
    Pass,
    Break,
    Continue,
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

#[derive(Debug, Clone)]
pub enum FStrPart {
    Lit(String),
    Expr(Expr),
    /// `{expr:spec}` — the format specification after the colon.
    Spec {
        expr: Expr,
        spec: String,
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
