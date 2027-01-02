//! Codegen state: the per-translation-unit `Codegen` struct, its scope/temp/label helpers,
//! and the bookkeeping types (`VarEntry`, `Scope`, `TempDrop`, loop-bound plans, …) that the
//! lowering passes thread through emission. Everything here is `pub(super)` inside `codegen`.
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use crate::ast::*;
use crate::diag::{Diagnostic, Result, Span};

use super::escape::EscapePlan;
use super::*;

#[derive(Clone)]
pub(super) struct FuncSig {
    /// Fixed parameters (Normal/KwOnly) in canonical order: positional-or-keyword first, then
    /// keyword-only. AX-054 variadic collectors are carried separately in `vararg_elem`/`kwarg_val`
    /// and appended to the physical ABI after these fixed parameters.
    pub(super) params: Vec<Type>,
    /// Declared parameter names, so `f(b=2)` can be matched to its slot.
    pub(super) param_names: Vec<String>,
    /// `def f(a: int, b: int = 3)` — the defaults are evaluated at the call site when the trailing
    /// arguments are omitted.
    pub(super) defaults: Vec<Option<Expr>>,
    /// `Normal` or `KwOnly` for each fixed parameter (always aligned with `params`).
    pub(super) param_kinds: Vec<ParamKind>,
    /// AX-054: declared element type of `*args` (or the value type of `**kwargs`), if present.
    pub(super) vararg_elem: Option<Type>,
    pub(super) kwarg_val: Option<Type>,
    pub(super) ret: Option<Type>,
    /// AX-044: `true` for `extern "C"` declarations, which use the default C calling convention
    /// and C-ABI type mappings instead of Archx's `fastcc`/`i64` ABI.
    pub(super) c_abi: bool,
    /// AX-044: per-parameter `@owned` annotation of an `extern "C"` declaration (default false =
    /// borrowed). A borrowed `str` -> `cstr` temporary is freed right after the call.
    pub(super) param_owned: Vec<bool>,
    /// AX-051: true when the function body contains `yield` / `yield from`. Its physical ABI
    /// returns a raw coroutine frame handle (`ptr`) that callers wrap in a tag-13 generator object.
    pub(super) is_generator: bool,
}

impl FuncSig {
    /// True when the function has a `*args` and/or `**kwargs` collector (AX-054).
    pub(super) fn is_variadic(&self) -> bool {
        self.vararg_elem.is_some() || self.kwarg_val.is_some()
    }

    /// Number of fixed positional-or-keyword parameters (the ones positional arguments can fill).
    pub(super) fn positional_count(&self) -> usize {
        self.param_kinds
            .iter()
            .filter(|k| **k == ParamKind::Normal)
            .count()
    }
}

#[derive(Clone)]
pub(super) struct MethodSig {
    pub(super) ir_name: String,
    pub(super) self_by_ptr: bool,
    pub(super) params: Vec<Type>,
    /// Declared parameter names (excluding `self`), used for keyword constructor/call binding.
    pub(super) param_names: Vec<String>,
    /// Declared default expressions aligned with `param_names`.
    pub(super) defaults: Vec<Option<Expr>>,
    pub(super) ret: Option<Type>,
}

#[derive(Clone)]
pub(super) enum VarStorage {
    Imm(String),
    Slot(String),
    Soa {
        struct_name: String,
        len_val: String,
        planes: Vec<(Type, String)>,
    },
}

#[derive(Clone)]
pub(super) struct VarEntry {
    pub(super) ty: Type,
    pub(super) storage: VarStorage,
    pub(super) is_param: bool,
    pub(super) region_depth: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum KnownLen {
    Const(i64),
    SameAsVar(String),
    SameAsArray(String),
}

#[derive(Clone)]
pub(super) enum DropTarget {
    DataPtr(String),
    /// AX-047: a ptr slot owning a heap buffer; cleared after free so an exception edge that
    /// re-enters cleanup from a later loop iteration cannot double-free a stale pointer.
    DataPtrSlot { ptr_slot: String },
    TypedSlot { ptr: String, ty: Type },
    /// AX-050 compat: one owned reference to a shared mutable-capture cell.
    CellRef { cell: String, ty: Type },
    /// AX-047: a ptr slot owning one reference to an exception object.
    ExcSlot { ptr: String },
}

/// AX-050 compat: preallocated heap cell backing a mutable captured local. `field` is the SSA
/// pointer to the value inside the cell; it doubles as the variable's ordinary `VarStorage::Slot`
/// pointer so reads, writes, and in-place container mutations all work unchanged.
#[derive(Clone)]
pub(super) struct CellSlot {
    pub(super) cell: String,
    pub(super) field: String,
    pub(super) ty: Type,
}

#[derive(Clone)]
pub(super) struct GenCtx {
    /// Alloca holding `%ArchxGenPromise = { %ArchxAny yielded, %ArchxAny sent }` in the coroutine
    /// frame; passed to `llvm.coro.id` and accessed from the runtime step helper via
    /// `llvm.coro.promise`.
    pub(super) promise: String,
    /// SSA name of the coroutine frame handle returned by `llvm.coro.begin`.
    pub(super) hdl: String,
    /// SSA name of the `token` from `llvm.coro.id`.
    pub(super) id: String,
    /// Label of the shared ramp return (the default arm of every suspend switch).
    pub(super) ramp_label: String,
    /// Label of the shared normal-completion path (final suspend + frame free).
    pub(super) finish_label: String,
    /// Label of the shared frame-free path (`llvm.coro.free` + `free`).
    pub(super) free_label: String,
}

#[derive(Clone)]
pub(super) struct TempDrop {
    pub(super) val: String,
    pub(super) ty: Type,
}

#[derive(Default)]
pub(super) struct Scope {
    pub(super) vars: HashMap<String, VarEntry>,
    pub(super) known_lens: HashMap<String, KnownLen>,
    pub(super) bounded_vars: HashSet<String>,
    pub(super) narrowed_optionals: HashSet<String>,
    pub(super) owned_buffers: Vec<DropTarget>,
    /// AX-047: exception-handler/finally scope; when the scope is dropped, restore
    /// `@__archx_exc_active` from this ptr slot (after dropping handler bindings).
    pub(super) active_restore: Option<String>,
}

#[derive(Clone)]
pub(super) enum RegionSave {
    Root,
    Nested {
        saved_cur: String,
        saved_end: String,
        saved_tail: String,
    },
}

/// AX-047: where an exception raised at the current codegen point must be delivered.
#[derive(Clone)]
pub(super) enum ExcTargetKind {
    /// Jump to this try statement's handler-dispatch label; pending stays set and the try scope
    /// (plus variables declared in the protected body) remains live for the handler and finally.
    Handler { label: String },
    /// Enter a `try...finally` frame's exception path (identified by frame id on `finally_stack`).
    Finally { frame_id: usize },
    /// Leave the current function: clean up all scopes/regions and return a zero/default value
    /// (or, in the root `main`, print the traceback and exit 1).
    Function,
}

/// One active exception handler boundary (AX-047).
#[derive(Clone)]
pub(super) struct ExcTarget {
    pub(super) kind: ExcTargetKind,
    /// Number of scopes to keep when unwinding to this target (`emit_drops_down_to` argument).
    pub(super) scope_depth: usize,
    pub(super) region_depth: usize,
    /// `finally_stack.len()` at the target; frames at/above this index are being overridden.
    pub(super) finally_depth: usize,
}

/// One active `try...finally` statement (AX-047). A single frame handles normal completion and all
/// abrupt transfers (`return`/`break`/`continue`/exception) through a completion record.
#[derive(Clone)]
pub(super) struct FinallyFrame {
    pub(super) id: usize,
    /// i32 completion record: 0 normal, 1 return, 2 break, 3 continue, 4 exception.
    pub(super) act_slot: String,
    /// ptr slot holding the propagating exception on the exception path.
    pub(super) exc_slot: String,
    /// ptr slot holding the active-exception value to restore after the finally body.
    pub(super) saved_active_slot: String,
    /// Typed slot holding the pending return value (`None` for void functions).
    pub(super) ret_slot: Option<String>,
    pub(super) ret_ir: Option<String>,
    /// Type whose drop is needed for a pending return value; `None` for scalar/void returns.
    pub(super) ret_drop_ty: Option<Type>,
    /// Scope count to keep when entering the finally from its protected body (try scope stays
    /// alive so the finally can still read variables assigned in the try body).
    pub(super) protected_scope_depth: usize,
    pub(super) region_depth: usize,
    /// Label where the finally body starts (after `saved_active`/`active` have been prepared).
    pub(super) finally_entry: String,
    /// Normal-path entry label: saves the current active pointer then branches to `finally_entry`.
    pub(super) finally_normal_entry: String,
    /// Label after normal completion of the finally body.
    pub(super) dispatch_label: String,
    /// True while compiling this frame's own finally body; transfers from here override it.
    pub(super) in_finally_body: bool,
    /// `loop_stack.len()` when the try statement was created: a break/continue whose target loop
    /// is at this depth (or deeper) must run this finally; outer loops skip it.
    pub(super) loop_depth: usize,
}

pub(super) struct LoopLabels {
    pub(super) break_label: String,
    pub(super) continue_label: String,
    pub(super) scope_depth: usize,
    pub(super) region_depth: usize,
    /// Slot that every `break` writes `false` into, so `for ... else:` can tell whether the loop
    /// finished normally. Present only while compiling a loop that has an `else` clause.
    pub(super) break_flag: Option<String>,
}

#[derive(Clone, Debug)]
pub(super) struct InductionBound {
    pub(super) var: String,
    pub(super) upper: UpperBound,
}

#[derive(Clone, Debug)]
pub(super) enum UpperBound {
    Const(i64),
    Var(String),
    LenOf(String),
}

#[derive(Clone)]
pub(super) enum StrideVal {
    Const,
    Var(String),
}

#[derive(Clone)]
pub(super) enum WhileBoundKind {
    Var(String),
    LenOf(String),
}

pub(super) struct StridedWhilePlan {
    pub(super) idx_slot: String,
    pub(super) stride: StrideVal,
    pub(super) bound: WhileBoundKind,
    pub(super) proven_bound: InductionBound,
}

pub(super) struct StringTable {
    pub(super) values: Vec<String>,
    pub(super) index: HashMap<String, usize>,
}

impl StringTable {
    pub(super) fn new() -> Self {
        Self {
            values: Vec::new(),
            index: HashMap::new(),
        }
    }

    pub(super) fn intern(&mut self, value: &str) -> String {
        if let Some(&i) = self.index.get(value) {
            return format!("@.str.{i}");
        }
        let i = self.values.len();
        self.values.push(value.to_string());
        self.index.insert(value.to_string(), i);
        format!("@.str.{i}")
    }
}

pub(super) struct Codegen {
    /// Imported functions: local bound name -> the defining module's mangled symbol (AX-033).
    pub(super) extern_symbols: std::collections::BTreeMap<String, String>,
    /// AX-035: what linkage visibility exported symbols are emitted with (`hidden` under `--lto`,
    /// so the LTO link may internalize and discard them; see `SymbolVisibility`).
    pub(super) visibility: SymbolVisibility,
    /// Mangled module-init symbols the root's `main` calls before user code, in topological
    /// order (a dependency's top-level statements are its initialization, like Python imports).
    pub(super) graph_inits: Vec<String>,
    /// AX-037: whether `std.sys` is linked in — gates the `@__archx_sys_init` call + declare.
    pub(super) uses_sys: bool,
    /// AX-098: selected sanitizer profile; gates IR-side CFI check emission.
    pub(super) sanitizer: Option<crate::sanitizer::Sanitizer>,
    /// Only the root module must define `main`; a dependency is a library.
    pub(super) requires_main: bool,
    /// True only for the root of the compiled module graph. Shared linkonce state (the exception
    /// runtime slots) is *defined* here and merely declared `external` in every other module,
    /// so the linker sees exactly one definition (LNK1227 avoidance on COFF).
    pub(super) is_root: bool,
    /// The dotted module name (`pkg.tools`) every emitted symbol is qualified with (AX-031):
    /// a function's ABI name is stable across rebuilds and unique across modules, which is what
    /// lets separately compiled objects link without colliding.
    pub(super) module: String,
    /// The contract this module is being lowered against. Behaviour that legitimately differs between
    /// the two dialects (value `repr`, integer width, string indexing) is selected from here and
    /// nowhere else, so "which dialect am I in?" has exactly one answer per module.
    pub(super) dialect: crate::dialect::Dialect,
    /// AX-046: target architecture/OS for platform runtime IR and C-ABI struct lowering.
    pub(super) target: crate::target::Target,
    pub(super) strings: StringTable,
    pub(super) structs: HashMap<String, Vec<Param>>,
    /// AX-052: resolved class/trait hierarchy, boxed set, and virtual method slots.
    pub(super) hierarchy: inheritance::Hierarchy,
    /// AX-052: the class whose method body is currently being lowered (`super()` resolves against it).
    pub(super) current_class: Option<String>,
    pub(super) enums: HashMap<String, EnumInfo>,
    pub(super) sigs: HashMap<String, FuncSig>,
    pub(super) methods: HashMap<(String, String), MethodSig>,
    pub(super) mutating_method_names: HashSet<String>,
    pub(super) adaptive_hints: AdaptiveHints,
    pub(super) scopes: Vec<Scope>,
    pub(super) stmt_temps: Vec<TempDrop>,
    pub(super) mutated_vars: HashSet<String>,
    pub(super) returned_vars: HashSet<String>,
    pub(super) loop_stack: Vec<LoopLabels>,
    /// Set by `for ... else:` right before compiling the loop; the next pushed `LoopLabels`
    /// takes ownership of it.
    pub(super) pending_break_flag: Option<String>,
    pub(super) loop_bounds: Vec<InductionBound>,
    pub(super) region_stack: Vec<RegionSave>,
    pub(super) func_region_slot: Option<String>,
    /// AX-094: function-local region used only by escape-proven non-escaping allocations.
    /// Kept separate from `func_region_slot` so lexical `region:` rewinds cannot reclaim it.
    pub(super) promo_region_slot: Option<String>,
    /// True while lowering the initializer of an escape-proven local binding.
    pub(super) promo_region_active: bool,
    /// Request for the next list literal/repeat allocation to use stack storage when viable.
    pub(super) stack_list_request: bool,
    /// SSA vector values backed by stack/region storage; their implicit POD drop has no free.
    pub(super) promoted_vector_data: HashSet<String>,
    /// Escape/promotion classification for the function currently being lowered.
    pub(super) escape_plan: EscapePlan,
    /// True once this function emitted a stack/region promotion (used for return safety proofs).
    pub(super) function_has_promotion: bool,
    /// Count of implicit frame-region allocations performed so far; used to attach a
    /// binding-level promotion proof to each escape-proven binding initializer.
    pub(super) promo_region_alloc_count: u32,
    pub(super) break_count: usize,
    pub(super) depth: usize,
    pub(super) next_tmp: usize,
    pub(super) next_label: usize,
    pub(super) terminated: bool,
    pub(super) current_ret: Option<Type>,
    pub(super) is_main: bool,
    /// True only for the synthesized module-level script wrapper, whose top-level bindings
    /// have module scope (AX-026: global-updated names must use the module slot, not shadow it).
    pub(super) is_script_main: bool,
    pub(super) allocas: String,
    pub(super) extra_helpers: String,
    pub(super) emitted_vec_drops: HashSet<String>,
    pub(super) emitted_vec_clones: HashSet<String>,
    pub(super) emitted_dict_drops: HashSet<String>,
    pub(super) emitted_dict_clones: HashSet<String>,
    pub(super) emitted_enum_drops: HashSet<String>,
    pub(super) emitted_enum_clones: HashSet<String>,
    pub(super) emitted_struct_drops: HashSet<String>,
    pub(super) emitted_struct_clones: HashSet<String>,
    /// AX-048: result layout key -> payload word count, and emitted per-type helpers.
    pub(super) result_layouts: std::collections::BTreeMap<String, usize>,
    pub(super) emitted_result_drops: HashSet<String>,
    pub(super) emitted_result_clones: HashSet<String>,
    pub(super) used_vec_type: bool,
    pub(super) used_str_type: bool,
    pub(super) used_dict_type: bool,
    pub(super) used_any_type: bool,
    /// Every `@archx_*` helper the emitted function bodies actually reference (AX-020). Computed by
    /// scanning the finished IR rather than tracked at call sites, so the set cannot drift from
    /// reality, and the per-helper emission gates read exactly what is needed.
    pub(super) referenced_helpers: std::collections::BTreeSet<String>,
    /// The hash/dict/any helpers, emitted during `collect_helper_references` so their own
    /// cross-references are visible to the emission gates; appended verbatim afterwards (AX-020).
    pub(super) helper_preamble: String,
    pub(super) used_dict_rt: bool,
    /// Per-family, per-operation dict/set probe usage (AX-020): a module that only inserts `str`
    /// keys never carries the `i64` probe or the lookup wrapper.
    pub(super) used_dict_i64_upsert: bool,
    pub(super) used_dict_i64_lookup: bool,
    pub(super) used_dict_i64_find: bool,
    pub(super) used_dict_str_upsert: bool,
    pub(super) used_dict_str_lookup: bool,
    pub(super) used_dict_str_find: bool,
    /// `dict.pop` / set removal needs the swap-remove helper; nothing else does.
    pub(super) used_dict_erase: bool,
    /// Compat `repr()` spelling of a `str` inside a printed container — the only caller of
    /// `@archx_str_print_repr`.
    pub(super) used_str_print_repr: bool,
    /// AX-024: the `@archx_str_repr` escaping helper is needed (container repr or `repr(str)`).
    pub(super) used_str_repr: bool,
    /// `@archx_str_from_slice` is also reachable from the `any` runtime (`type_name`, `to_str`), so
    /// it gets its own flag instead of piggy-backing on the str helpers that feed it (AX-020).
    pub(super) used_str_from_slice: bool,
    /// `@archx_str_slice` — str slicing, as opposed to the container slicing the rest of the slice
    /// runtime serves (AX-020).
    pub(super) used_str_slice: bool,
    /// `print()` with default `sep`/`end` emits `putchar` directly instead of going through
    /// `@archx_str_print`, so the declaration follows its own flag (AX-020).
    pub(super) used_putchar: bool,
    pub(super) used_any_rt: bool,
    pub(super) used_slice_rt: bool,
    pub(super) used_key_fail: bool,
    pub(super) used_type_fail: bool,
    pub(super) used_region: bool,
    pub(super) used_malloc: bool,
    pub(super) used_calloc: bool,
    pub(super) used_realloc: bool,
    pub(super) used_free: bool,
    pub(super) used_memset: bool,
    pub(super) used_memcpy: bool,
    /// `@llvm.memmove` for slice-assignment tail moves (AX-026).
    pub(super) used_memmove: bool,
    pub(super) used_smul_ovf: bool,
    pub(super) used_array_print: bool,
    pub(super) used_print_inline: bool,
    pub(super) used_print_float: bool,
    /// AX-069: a float `round(x, ndigits)` call needs the decimal-exact runtime helper.
    pub(super) used_round_f64: bool,
    /// AX-069: an `int`/`float` comparison needs the exact mixed-type comparison helper.
    pub(super) used_cmp_i64_f64: bool,
    /// AX-069: a large `int / int` uses the exact 64-bit long-division helper for correct rounding.
    pub(super) used_int_div_exact: bool,
    pub(super) used_str_eq: bool,
    pub(super) used_str_concat: bool,
    pub(super) used_str_print: bool,
    /// `print(..., file=handle)` renders values through `emit_value_to_str` and writes them with
    /// the per-module `@__archx_print_to_stream` helper (AX-041); module-local so a program can
    /// pass a `std.fs` handle without importing `std.io`.
    pub(super) used_file_print: bool,
    pub(super) used_str_drop: bool,
    pub(super) used_str_clone: bool,
    pub(super) used_str_promote: bool,
    pub(super) used_str_from_int: bool,
    pub(super) used_str_from_float: bool,
    pub(super) used_int_from_str: bool,
    pub(super) used_float_from_str: bool,
    pub(super) used_input: bool,
    pub(super) used_str_repeat: bool,
    pub(super) used_str_find: bool,
    pub(super) used_str_count: bool,
    pub(super) used_str_starts_ends: bool,
    pub(super) used_str_strip: bool,
    pub(super) used_str_strip_chars: bool,
    pub(super) used_str_case: bool,
    pub(super) used_str_split_ws: bool,
    pub(super) used_str_split_sep: bool,
    pub(super) used_str_replace: bool,
    /// `str.isdigit`/`isalpha`/`isalnum`/`isspace`/`isupper`/`islower` (AX-042 primitives).
    pub(super) used_str_classify: bool,
    pub(super) used_str_byte_at: bool,
    pub(super) used_str_cmp: bool,
    /// AX-044: an `extern "C"` call converted a `str` argument to a temporary `cstr`.
    pub(super) used_cstr_from_str: bool,
    /// AX-044: `str(cstr)` converted a raw C string into an owned Archx string.
    pub(super) used_str_from_cstr: bool,
    /// Module-level literal constants (`LIMIT = 10`) and the `global` names that may see them.
    pub(super) consts: HashMap<String, (Type, Expr)>,
    pub(super) declared_globals: HashSet<String>,
    /// Module-level `global`-declared bindings that are assigned inside functions: `name ->
    /// (type, "@g.<name>" slot)`. Emitted as zero-initialized module globals and assigned by
    /// `global` functions in module order from `main`'s prologue.
    pub(super) global_slots: HashMap<String, (Type, String)>,
    /// `(global name, literal initializer)` pairs seeded at the top of `main`.
    pub(super) module_global_seeds: Vec<(String, Expr)>,
    /// Names a `del` statement removes: never slotted, never dropped at scope exit.
    pub(super) deleted_vars: HashSet<String>,
    pub(super) sort_tmp_slot: Option<String>,
    /// Size in bytes of the allocated `sort_tmp_slot` scratch record.
    pub(super) sort_tmp_bytes: i64,
    pub(super) used_pow_f64: bool,
    pub(super) used_floor_f64: bool,
    pub(super) used_fabs_f64: bool,
    pub(super) used_sqrt_f64: bool,
    pub(super) used_fptosi_sat: bool,
    pub(super) used_bounds_fail: bool,
    pub(super) used_neg_len_fail: bool,
    pub(super) used_pop_empty_fail: bool,
    pub(super) used_div_zero_fail: bool,
    /// Emit the `@archx_int_overflow_fail` panic handler in this module.
    pub(super) used_int_overflow_fail: bool,
    /// The module called `wrapping_add/sub/mul`, i.e. it deliberately opted out of trapping `int`
    /// arithmetic on at least one path. Recorded in the module flags (AX-002).
    pub(super) used_wrapping: bool,
    /// The safety opt-outs of the function currently being lowered (AX-022). Reset by `gen_func`;
    /// default (all checks on) outside any function.
    pub(super) cur_safety: crate::ast::SafetyOptOuts,
    /// AX-047: active exception handler/finally scopes and completion frames (compat only).
    pub(super) exc_targets: Vec<ExcTarget>,
    pub(super) finally_stack: Vec<FinallyFrame>,
    pub(super) used_exception_rt: bool,
    /// AX-049: first-class function values / closure environments.
    pub(super) used_fn_clone_helper: bool,
    pub(super) used_fn_drop_helper: bool,
    pub(super) emitted_fn_any_thunks: HashSet<String>,
    pub(super) emitted_fn_static_envs: HashSet<String>,
    pub(super) emitted_closures: HashSet<String>,
    /// AX-050 compat: heap-cell backed mutable captures for the function being lowered.
    pub(super) cell_vars: HashMap<String, Type>,
    pub(super) cell_slots: HashMap<String, CellSlot>,
    pub(super) emitted_cell_drops: HashSet<String>,
    pub(super) next_finally_id: usize,
    /// Name recorded in traceback frames (`<module>` for script bodies, otherwise the function or
    /// `Class.method` name).
    pub(super) current_func_name: String,
    /// True while emitting a runtime thunk body (AX-060): compat type-guard failures inside the
    /// thunk publish a pending exception and return zero so the caller's `emit_exc_check` can
    /// push its call-site frame, rather than routing through the enclosing program `main` exit.
    pub(super) in_runtime_thunk: bool,
    /// Current statement line for runtime-created exceptions whose helper does not carry a span.
    pub(super) current_line: usize,
    /// Source-file display name used in traceback frames.
    pub(super) source_file: String,
    pub(super) used_neg_exp_fail: bool,
    pub(super) used_zero_step_fail: bool,
    pub(super) used_parse_fail: bool,
    pub(super) used_value_missing_fail: bool,
    pub(super) used_copysign_f64: bool,
    pub(super) used_rint_f64: bool,
    pub(super) used_sprintf_fmt: bool,
    pub(super) used_int_to_base_raw: bool,
    pub(super) used_str_percent_suffix: bool,
    pub(super) used_str_pad: bool,
    pub(super) used_int_to_base_str: bool,
    pub(super) used_assert_fail: bool,
    pub(super) used_oom_fail: bool,
    pub(super) used_bigint: bool,
    pub(super) used_bigint_narrow_fail: bool,
    /// AX-028: compat code-point string helpers (cp len/index/slice, ord/chr, find fixup).
    pub(super) used_str_cp: bool,
    /// AX-028: full Unicode `str.upper`/`str.lower` (tables + runtime).
    pub(super) used_str_ucase: bool,
    pub(super) used_str_title: bool,
    /// AX-028: compat format-width padding measures code points, not bytes.
    pub(super) used_str_pad_cp: bool,
    /// AX-068: compile-time proof records emitted with IR values/metadata.
    pub(super) proofs: ProofRegistry,
    /// AX-051: coroutine lowering state while compiling a generator function, `None` otherwise.
    pub(super) gen_ctx: Option<GenCtx>,
    /// AX-051: the module uses the generator runtime (coroutine frame/step/wrapper helpers).
    pub(super) used_generator: bool,
}


impl Codegen {
    /// AX-054: the physical LLVM-facing type of a source parameter. `*args` and `**kwargs` are
    /// lowered to one packed container parameter: compat uses a boxed dynamic tuple (`any`) and
    /// `dict[str, any]`; native uses an owned `list[T]` / `dict[str, T]` fastcc value (borrowed by
    /// the callee, dropped by the caller after the call).
    pub(super) fn lowered_param_type(&self, kind: ParamKind, ty: &Type) -> Type {
        match kind {
            ParamKind::Normal | ParamKind::KwOnly => ty.clone(),
            ParamKind::VarArgs => {
                if self.is_compat() {
                    Type::Any
                } else {
                    Type::Array(Box::new(ty.clone()))
                }
            }
            ParamKind::KwArgs => Type::Dict(
                Box::new(Type::Str),
                Box::new(if self.is_compat() {
                    Type::Any
                } else {
                    ty.clone()
                }),
            ),
        }
    }

    pub(super) fn mark_runtime_type(&mut self, ty: &Type) {
        mark_type_usage(
            ty,
            &mut self.used_vec_type,
            &mut self.used_str_type,
            &mut self.used_dict_type,
            &mut self.used_any_type,
        );
        self.note_result_type(ty);
    }

    pub(super) fn enter_depth(&mut self, span: Span) -> Result<()> {
        self.depth += 1;
        if self.depth > MAX_NESTING {
            self.depth -= 1;
            return Err(Diagnostic::new(
                format!("maximum nesting depth ({MAX_NESTING}) exceeded"),
                span,
            ));
        }
        Ok(())
    }

    pub(super) fn active_region_arg(&self) -> String {
        if !self.region_stack.is_empty() {
            self.func_region_slot.clone().unwrap()
        } else {
            "null".to_string()
        }
    }

    pub(super) fn lookup_var(&self, name: &str) -> Option<&VarEntry> {
        for scope in self.scopes.iter().rev() {
            if let Some(entry) = scope.vars.get(name) {
                return Some(entry);
            }
        }
        None
    }

    pub(super) fn lookup_known_len(&self, name: &str) -> Option<&KnownLen> {
        for scope in self.scopes.iter().rev() {
            if let Some(k) = scope.known_lens.get(name) {
                return Some(k);
            }
        }
        None
    }

    pub(super) fn next_tmp(&mut self) -> String {
        let id = self.next_tmp;
        self.next_tmp += 1;
        format!("%t{id}")
    }

    pub(super) fn next_slot(&mut self, hint: &str) -> String {
        let id = self.next_tmp;
        self.next_tmp += 1;
        let clean: String = hint
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '.' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        format!("%{clean}.{id}")
    }

    pub(super) fn fresh_label(&mut self, prefix: &str) -> String {
        let id = self.next_label;
        self.next_label += 1;
        format!("{prefix}.{id}")
    }

    pub(super) fn start_block(&mut self, label: &str, out: &mut String) {
        let _ = writeln!(out, "{label}:");
        self.terminated = false;
    }

    pub(super) fn emit_br(&mut self, target: &str, out: &mut String) {
        let _ = writeln!(out, "  br label %{target}");
        self.terminated = true;
    }

    pub(super) fn emit_cond_br(&mut self, cond: &str, then_lbl: &str, else_lbl: &str, out: &mut String) {
        let _ = writeln!(
            out,
            "  br i1 {cond}, label %{then_lbl}, label %{else_lbl}"
        );
        self.terminated = true;
    }

}
