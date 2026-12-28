#![allow(dead_code)]
//! AX-047: the built-in compat-dialect exception hierarchy.
//!
//! This module is the single source of truth for exception class names, stable numeric ids
//! (stored in the runtime `%ArchxExc` header), and the ancestor masks used by `except` matching.
//! Ids must fit in a `u64` bitmask (there are currently far fewer than 64 classes); matching a
//! thrown exception against an `except T` clause is a single bit test of `ancestors(kind)`.
//!
//! Ordering is deliberately preorder so the printed hierarchy reads like CPython's. The table is
//! shared by the parser (validating `except` names), the codegen (constructing exceptions and
//! handler masks), and the runtime-IR emitter (class names in tracebacks).

/// One built-in exception class: source name, parent class id (None for `BaseException`).
pub struct ExcClass {
    pub name: &'static str,
    pub parent: Option<u16>,
}

/// Stable numeric ids referenced by the runtime helpers. Keep in sync with `CLASSES` order.
pub const BASE_EXCEPTION: u16 = 0;
pub const EXCEPTION: u16 = 1;
pub const ARITHMETIC_ERROR: u16 = 2;
pub const ZERO_DIVISION_ERROR: u16 = 3;
pub const OVERFLOW_ERROR: u16 = 4;
pub const FLOATING_POINT_ERROR: u16 = 5;
pub const LOOKUP_ERROR: u16 = 6;
pub const INDEX_ERROR: u16 = 7;
pub const KEY_ERROR: u16 = 8;
pub const VALUE_ERROR: u16 = 9;
pub const TYPE_ERROR: u16 = 10;
pub const ASSERTION_ERROR: u16 = 11;
pub const RUNTIME_ERROR: u16 = 12;
pub const MEMORY_ERROR: u16 = 13;
pub const NAME_ERROR: u16 = 14;
pub const UNBOUND_LOCAL_ERROR: u16 = 15;
pub const OS_ERROR: u16 = 16;
pub const IMPORT_ERROR: u16 = 17;
pub const STOP_ITERATION: u16 = 18;
pub const SYSTEM_EXIT: u16 = 19;
pub const KEYBOARD_INTERRUPT: u16 = 20;
pub const GENERATOR_EXIT: u16 = 21;

/// The hierarchy in id order. `parent` indices refer to earlier entries.
pub const CLASSES: &[ExcClass] = &[
    ExcClass { name: "BaseException", parent: None },
    ExcClass { name: "Exception", parent: Some(BASE_EXCEPTION) },
    ExcClass { name: "ArithmeticError", parent: Some(EXCEPTION) },
    ExcClass { name: "ZeroDivisionError", parent: Some(ARITHMETIC_ERROR) },
    ExcClass { name: "OverflowError", parent: Some(ARITHMETIC_ERROR) },
    ExcClass { name: "FloatingPointError", parent: Some(ARITHMETIC_ERROR) },
    ExcClass { name: "LookupError", parent: Some(EXCEPTION) },
    ExcClass { name: "IndexError", parent: Some(LOOKUP_ERROR) },
    ExcClass { name: "KeyError", parent: Some(LOOKUP_ERROR) },
    ExcClass { name: "ValueError", parent: Some(EXCEPTION) },
    ExcClass { name: "TypeError", parent: Some(EXCEPTION) },
    ExcClass { name: "AssertionError", parent: Some(EXCEPTION) },
    ExcClass { name: "RuntimeError", parent: Some(EXCEPTION) },
    ExcClass { name: "MemoryError", parent: Some(EXCEPTION) },
    ExcClass { name: "NameError", parent: Some(EXCEPTION) },
    ExcClass { name: "UnboundLocalError", parent: Some(NAME_ERROR) },
    ExcClass { name: "OSError", parent: Some(EXCEPTION) },
    ExcClass { name: "ImportError", parent: Some(EXCEPTION) },
    ExcClass { name: "StopIteration", parent: Some(EXCEPTION) },
    ExcClass { name: "SystemExit", parent: Some(BASE_EXCEPTION) },
    ExcClass { name: "KeyboardInterrupt", parent: Some(BASE_EXCEPTION) },
    ExcClass { name: "GeneratorExit", parent: Some(BASE_EXCEPTION) },
];

/// Human-readable class name for an id (falls back to `Exception` for a corrupt object).
pub fn kind_name(kind: u16) -> &'static str {
    CLASSES
        .get(kind as usize)
        .map(|c| c.name)
        .unwrap_or("Exception")
}

/// Resolve a built-in exception class name. Returns `None` for unknown names.
pub fn kind_from_name(name: &str) -> Option<u16> {
    CLASSES
        .iter()
        .position(|c| c.name == name)
        .map(|i| i as u16)
}

/// `true` when `name` is a built-in exception class constructor (accepted in `raise`/`except`).
pub fn is_exception_name(name: &str) -> bool {
    kind_from_name(name).is_some()
}

/// Bitmask of `kind` and all of its ancestors: a thrown exception of class `kind` matches an
/// `except T` clause whose target mask contains any bit set here.
pub fn ancestor_mask(kind: u16) -> u64 {
    let mut mask = 0u64;
    let mut cur = Some(kind);
    let mut guard = 0usize;
    while let Some(k) = cur {
        if (k as usize) >= CLASSES.len() || guard > CLASSES.len() {
            break;
        }
        mask |= 1u64 << (k as u32);
        cur = CLASSES[k as usize].parent;
        guard += 1;
    }
    if mask == 0 {
        mask = 1u64 << EXCEPTION;
    }
    mask
}

/// Mask for a list of `except` target names (each already validated). Multiple names OR their
/// class bits; a thrown exception matches when `ancestor_mask(thrown) & target_mask != 0`.
pub fn target_mask(names: &[String]) -> u64 {
    let mut mask = 0u64;
    for name in names {
        if let Some(kind) = kind_from_name(name) {
            mask |= 1u64 << (kind as u32);
        }
    }
    mask
}

/// All names joined for diagnostics that list the supported classes.
pub fn supported_names() -> String {
    CLASSES
        .iter()
        .map(|c| c.name)
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hierarchy_masks_follow_parents() {
        assert_ne!(ancestor_mask(ZERO_DIVISION_ERROR) & (1 << ARITHMETIC_ERROR), 0);
        assert_ne!(ancestor_mask(ZERO_DIVISION_ERROR) & (1 << EXCEPTION), 0);
        assert_eq!(ancestor_mask(ZERO_DIVISION_ERROR) & (1 << KEY_ERROR), 0);
        assert_eq!(ancestor_mask(SYSTEM_EXIT) & (1 << EXCEPTION), 0);
        assert_ne!(ancestor_mask(SYSTEM_EXIT) & (1 << BASE_EXCEPTION), 0);
    }

    #[test]
    fn names_round_trip() {
        for (i, c) in CLASSES.iter().enumerate() {
            assert_eq!(kind_from_name(c.name), Some(i as u16));
            assert_eq!(kind_name(i as u16), c.name);
        }
        assert_eq!(kind_from_name("NotARealException"), None);
    }
}
