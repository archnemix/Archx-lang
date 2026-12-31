# AX-052 — Class inheritance, `super()`, vtables and traits/interfaces

## What was built

* `class B(A):` single-inheritance class declarations, including parameter lists in base
  position (`class C(A, Trait1, Trait2):`) and abstract-free subclasses with inherited
  constructors/methods/fields.
* `super()` inside methods: `super().__init__(...)`, `super().method(...)`, keyword arguments
  and defaults on method/constructor/super calls.
* Per-class vtables for virtual methods with **static devirtualization where provable**
  (leaf classes, methods not overridden by any descendant, or traits with one implementation)
  and indirect vtable-slot calls otherwise.
* Reference-counted heap objects for polymorphic types: shared identity, field mutation through
  base references, deterministic RAII destruction.
* `trait Name:` / `protocol Name:` / `interface Name:` interface declarations with method signatures (optionally
  `pass` or `...` stubs), trait inheritance (`trait D(B):`), and implementation via the base
  list of a `class` or `struct`.
* Dynamic `any` integration: tag 12 carries boxed objects with their runtime descriptor, so
  mixed polymorphic lists, dynamic method dispatch, dynamic field reads/writes,
  `isinstance(..., BaseOrTrait)` and `type(x)` resolve the dynamic class.
* Native dialect: ordinary `struct` (and base-less `class`) declarations remain the exact
  pre-existing fixed-layout value types (`%ArchxStruct_X = { fields }`), preserving SoA/benchmark
  behavior and value semantics. Native inheritance/trait participation opts into the boxed
  representation. Compat dialect: every `class` keyword declaration is a Pythonic shared-
  reference object; `struct` remains the explicit value-layout escape hatch.

## Syntax

```text
trait Shape:
    def area(self) -> float
    def label(self) -> str          # or: def label(self) -> str: ... / pass

class Rect(Shape):
    w: float
    h: float
    def __init__(self, w: float, h: float):
        self.w = w
        self.h = h
    def area(self) -> float:
        return self.w * self.h
    def label(self) -> str:
        return "rect"

class Square(Rect):
    def __init__(self, s: float):
        super().__init__(s, s)
    def label(self) -> str:
        return "square"
```

`trait` / `protocol` / `interface` are contextual declaration heads at top level, so they
remain usable as ordinary identifiers elsewhere. Compatibility classes implementing a trait may
omit return annotations on untyped protocol methods (the parser gives unannotated compat
protocol methods the dynamic `any` return type).

## Representation

A polymorphic type X (one that has a class base/trait, is an ancestor base of such a type, or
is a compat `class`) is lowered to:

```llvm
%ArchxStruct_X = type { ptr }                       ; language handle (thin wrapper)
%ArchxObj_X    = type { ptr, i64, <base fields...>, <own fields...> }
```

* Handle `%ArchxStruct_X` is `{ ptr }` around the heap object pointer. Keeping the handle as a
  one-field struct lets the existing `ir_type(Type::Struct)` / ownership / array / dictionary
  machinery work unchanged; a width-one wrapper optimizes away in LLVM.
* Heap object slot 0 is the vtable pointer, slot 1 is the reference count (`i64`), followed by
  fields in **base-first order**. A base field therefore has the same offset in every derived
  object, so base methods and `super()` can operate directly on a derived object pointer with
  no this-adjustment thunks.
* Fields are zero-initialized at construction before `__init__` (or direct field construction)
  runs. Destruction is dynamic: refcount zero loads the destructor pointer from the object's
  vtable, drops all effective fields, and frees the object.
* Every concrete class has:
  * `@archx_desc_X = private constant { ptr parent, ptr name_ptr, i64 name_len, i64 tid,
    i64 trait_mask }` — descriptor used for `type(x)`, `isinstance`, and any-to-boxed guards;
  * `@archx_vtable_X = private constant [N x ptr] [ptr @archx_dtor_X, ptr @archx_desc_X,
    ptr @method_slot_2, ...]` — vtable whose method slots are a deterministic global list of
    virtual method names (sorted), so unrelated hierarchies share slot numbering without
    per-hierarchy table types.
* Trait values use the same `{ ptr }` handle and the same vtable slots. Trait method
  signatures are validated against each implementing class's resolved method (exact parameter
  and return types) so direct and indirect calls agree on the `fastcc` ABI.
* `__init__` is resolved statically along the class chain at construction time (so an
  inherited base `__init__` runs for a subclass with no own constructor, and a concrete
  subclass may change its constructor parameter list). It is not a virtual slot.

Reference counting is non-atomic (Archx is single-threaded today; AX-061 would need atomic
counts for shared multi-threaded objects), uses plain `add`/`sub` without `nsw`/`nuw`, and
handles null handles defensively. Objects of loop-carried local variables are cloned/dropped by
the existing scope/temp ownership machinery.

## Approach comparison (LLVM-focused)

| Option | Runtime cost | Safety / layout | Flexibility | Verdict |
| --- | --- | --- | --- | --- |
| **C++/Itanium-style vtable ABI** (`_ZTV*`, RTTI, `invoke`/landingpads) | Inline loads comparable, but requires C++ ABI matching per target | Needs platform exception personalities and precise EH tables; Archx compat exceptions use an explicit TLS pending-slot with ordinary CFG cleanup, native uses traps/Result, and Windows MSVC vs Itanium ABI differ | High for C++ interop, but Archx has no C++ ABI contract | Rejected: enormous ABI/EH surface for no benefit; Archx objects stay private `fastcc` values |
| **Value structs with base-field prefix** (`%B = { A fields, B fields }`) | Zero indirection, best for monomorphic static use | A base-typed variable/array slot cannot hold a larger derived value; truncating to base loses derived fields and identity; slicing mutates a copy; `super()`/virtual dispatch need dynamic type | Poor for Pythonic reference semantics | Rejected for polymorphic classes; **kept** for declarations without bases (native `struct` path untouched) |
| **Tagged union / fat value** (`{ tag, max payload }`) | No heap alloc, but every value pays max-size + tag copy; requires closed-world max-field computation | Sound for closed finite hierarchies; generic/recursive field growth hard; loses nominal static dispatch and reference identity | Poor for open/compat classes and mutation sharing | Rejected |
| **`any`-style boxed dispatch for everything** | Every field/arg boxed into 24 B tagged words; dynamic checks on every call | Safe but gives up typed layouts and devirtualization; breaks native struct performance | High | Rejected for typed class/trait calls; only the existing dynamic `any` tier uses it (extended with tag 12) |
| **RC heap object + handle `{ptr}` + private constant vtables + global method slots + descriptors (chosen)** | One allocation per object; typed base reference is one pointer; direct calls when hierarchy proves a single implementation, otherwise vtable load + indirect `fastcc` call; no EH tables | Base-first field prefix gives exact offset agreement; every call target validated; refcount + dynamic destructor make lifetime deterministic; descriptor guards prevent wrong-type unboxing | Single inheritance + multiple traits; compat identity semantics; native value structs unaffected; `any` interop via tag 12 | **Chosen** |

### LLVM mechanisms evaluated

* **Opaque pointers + `getelementptr` on `ptr`**: `emit_vtable_load` loads the vtable pointer
  from offset 0 and GEPs slot `k` with element type `ptr`. Different concrete vtables can be
  different-length constants because only the shared prefix indices matter, so no vtable named
  type or broken bitcast is needed.
* **Indirect `fastcc` calls through loaded function pointers**: `call fastcc <ret> %fp(ptr %obj, ...)`.
  The object pointer is the uniform first parameter for every polymorphic method; base and
  derived implementations therefore share an ABI with no thunks.
* **Static devirtualization (chosen over `llvm.type` metadata/CFI hooks)**: because all type
  and method declarations are visible per module, the resolver computes whether a receiver's
  static type has one possible implementation across its subtype closure. That turns leaf
  class calls and non-overridden inherited methods into direct `fastcc` calls. LLVM can inline
  them and optimize fields; the fallback vtable load is a plain load. `!llvm.type` metadata or
  CFI type checks were considered but rejected: they add metadata/relocation weight and only
  describe types to CFI/sanitizer consumers, whereas the validated dispatch already makes
  slot type misuse impossible; they would not improve devirtualization.
* **Descriptor chain / finite compare**: descriptors include parent and trait-mask fields;
  `isinstance`/unbox on a finite module's class set compares against the concrete class
  descriptors that satisfy the target (the compiler knows the finite set), avoiding a runtime
  loop while still handling inheritance and traits.
* **Proof invariant**: all refcount arithmetic and new address calculations use plain LLVM
  instructions; no new `nsw`/`nuw` flags were introduced, so no additional proof markers are
  required. Existing proof markers remain intact and `tools/audit_proofs.py` passes.

## Semantics and MRO

* Single class inheritance chain: method lookup walks `X -> base -> ...`; the first declared
  method wins. Overrides must match the inherited method's parameter and return types (except
  `__init__`, whose parameters are resolved per concrete class).
* Trait list order/duplicates handled nominally; trait methods flatten transitively through
  `trait D(B)`. A class implementing a trait must resolve every required method (own or
  inherited) with a matching signature; multiple traits are supported. Traits are pure
  interfaces (no default method bodies).
* Fields are inherited base-first; redeclaring an inherited field name is an error.
* `super()` is statically resolved to the immediate base class's resolved method
  implementation and passes the same object pointer (`super()` with arguments is rejected).
* Compat `class` values are reference objects (`a = B(); b = a; b.field = ...` is visible through
  `a`), matching CPython identity/mutation semantics; native `struct` values keep copy
  semantics and the existing transparent SoA path.

## Dynamic `any` integration (tag 12)

Boxed class/trait handles stored in `any` use tag 12:
`{ tag=12, w1 = ptr|alloc_tag pointing to an 8-byte cell holding the object pointer,
w2 = ptrtoint(dynamic descriptor) }`.
The runtime drop/clone arms decrement/increment the object's reference count using the dynamic
destructor and copy the small cell; `archx_any_type_name` reads the descriptor's name; dynamic
method calls dispatch through the global vtable slot (or direct call when every concrete class
resolves the same owner) after validating uniform signatures; dynamic field access resolves the
field offset from the descriptor. A method name shared with a built-in `any` method
(`get`, `pop`, `append`, string methods, ...) is dispatched on the runtime tag so a user
class method is not shadowed by the container arm.

## Deliberate limits

* **Single class inheritance** (multiple class bases rejected with a clear diagnostic); multiple
  traits/interfaces are supported. Linear-chain MRO plus trait flattening only.
* **Traits are pure interfaces** — no trait default method bodies or associated types; trait
  method signatures must match implementations exactly (untyped compat protocol methods use the
  dynamic `any` return type).
* No metaclasses, class attributes/statics, descriptors, or `__slots__`.
* No virtual `__init__`/`__new__` dispatch; construction resolves the first `__init__` in the
  class chain statically. Explicit calls to `__init__` on an object dispatch statically too.
* **Reference cycles leak** (no cycle collector/tracing GC); acyclic sharing is freed
  deterministically by refcount.
* Class/trait types cannot cross the C ABI (`extern "C"`, C-ABI library exports reject them);
  plain value structs remain C-ABI compatible.
* Cross-module trait declarations are not yet grafted by `graft.rs` (imported classes/structs
  with inherited bases are preserved in the grafted `StructDef`, but a trait itself is not yet
  part of `GraphImports`).
* Dynamic calls through `any` require all implementations of the method to have identical
  parameter/return types; incompatible overloads across unrelated classes produce a compile-time
  ambiguity diagnostic.
