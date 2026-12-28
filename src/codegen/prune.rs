//! AX-020: final reference-driven pruning of dead private runtime helpers.
//!
//! Codegen emits runtime helpers behind feature flags, and some flags are set by paths that
//! later branch to compat exceptions (raising instead of calling a native trap helper) or by
//! conservative helper-family dependencies. Those flags can leave a `define private @archx_*`
//! helper in the module even though no emitted instruction references it. LLVM would discard the
//! private definition during optimization, but the IR-level check and the unoptimized artifact
//! should not carry dead runtime code. This pass computes reachability over private `@archx_*`
//! function definitions from all non-private roots and drops unreachable ones. It is deliberately
//! conservative: anything referenced from a root, a global initializer, metadata, or another
//! reachable helper is kept; user functions (including private `@archx_fn_*`) are never removed.

use std::collections::{BTreeSet, HashMap};

#[derive(Default)]
struct Block {
    lines: String,
    /// `Some(name)` for a prunable private helper definition.
    helper: Option<String>,
}

fn references_in(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'@' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len()
                && (bytes[end].is_ascii_alphanumeric()
                    || matches!(bytes[end], b'_' | b'.' | b'$'))
            {
                end += 1;
            }
            if end > start {
                out.insert(text[start..end].to_string());
            }
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

fn helper_name(def_line: &str) -> Option<String> {
    if !def_line.starts_with("define ") || !def_line.contains(" private ") {
        return None;
    }
    let at = def_line.find('@')?;
    let rest = &def_line[at + 1..];
    let end = rest.find('(')?;
    let name = &rest[..end];
    if name.starts_with("archx_")
        && !name.starts_with("archx_fn_")
        && !name.starts_with("archx_init_")
        && !name.starts_with("archx_export_")
    {
        Some(name.to_string())
    } else {
        None
    }
}

/// A complete single-line private runtime string/table global, named with the `.` runtime
/// namespace convention (`@.fmt.str`, `@.err.bounds`, ...). Removed when unreferenced.
fn private_global_name(line: &str) -> Option<String> {
    if !line.starts_with('@') || !(line.contains(" = private ") || line.contains(" = internal ")) {
        return None;
    }
    // Multi-line constants start with a trailing `[`; they are not classified from line one.
    if line.trim_end().ends_with('[') {
        return None;
    }
    let eq = line.find(" = ")?;
    let name = line[1..eq].trim();
    if name.starts_with('.') {
        Some(name.to_string())
    } else {
        None
    }
}

fn split_blocks(ir: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut current: Option<(String, bool)> = None; // (helper name or "", is helper)
    let mut current_text = String::new();
    let mut non_helper_text = String::new();

    let flush_non_helper = |blocks: &mut Vec<Block>, text: &mut String| {
        if !text.is_empty() {
            blocks.push(Block {
                lines: std::mem::take(text),
                helper: None,
            });
        }
    };

    for line in ir.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if let Some((name, _is_helper)) = current.as_ref() {
            current_text.push_str(line);
            if trimmed == "}" {
                let helper = if name.is_empty() {
                    None
                } else {
                    Some(name.clone())
                };
                blocks.push(Block {
                    lines: std::mem::take(&mut current_text),
                    helper,
                });
                current = None;
            }
            continue;
        }
        if line.starts_with("define ") {
            flush_non_helper(&mut blocks, &mut non_helper_text);
            if let Some(name) = helper_name(line) {
                current = Some((name, true));
            } else {
                current = Some((String::new(), false));
            }
            current_text.push_str(line);
            // A definition with an empty body cannot happen in generated IR, but guard anyway.
            if trimmed == "}" {
                let helper = if current.as_ref().is_some_and(|(n, _)| !n.is_empty()) {
                    current.as_ref().map(|(n, _)| n.clone())
                } else {
                    None
                };
                blocks.push(Block {
                    lines: std::mem::take(&mut current_text),
                    helper,
                });
                current = None;
            }
        } else if let Some(name) = private_global_name(trimmed) {
            flush_non_helper(&mut blocks, &mut non_helper_text);
            blocks.push(Block {
                lines: line.to_string(),
                helper: Some(name),
            });
        } else {
            non_helper_text.push_str(line);
        }
    }
    if let Some((name, _)) = current {
        blocks.push(Block {
            lines: current_text,
            helper: if name.is_empty() { None } else { Some(name) },
        });
    }
    flush_non_helper(&mut blocks, &mut non_helper_text);
    blocks
}

pub(super) fn prune_dead_private_helpers(ir: &str) -> String {
    let blocks = split_blocks(ir);
    let mut roots = BTreeSet::new();
    let mut bodies: HashMap<String, String> = HashMap::new();
    for block in &blocks {
        match &block.helper {
            Some(name) => {
                bodies.insert(name.clone(), block.lines.clone());
            }
            None => {
                roots.extend(references_in(&block.lines));
            }
        }
    }
    let mut reachable = roots;
    loop {
        let mut grew = false;
        for (name, body) in &bodies {
            if reachable.contains(name) {
                for r in references_in(body) {
                    grew |= reachable.insert(r);
                }
            }
        }
        if !grew {
            break;
        }
    }
    let mut out = String::with_capacity(ir.len());
    for block in blocks {
        match &block.helper {
            Some(name) if !reachable.contains(name) => {}
            _ => out.push_str(&block.lines),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_reachable_helpers_and_drops_dead_ones() {
        let ir = r#"
define i32 @main() {
entry:
  %x = call i32 @archx_live()
  ret i32 %x
}
define private fastcc i32 @archx_live() {
entry:
  %v = call i32 @archx_leaf()
  ret i32 %v
}
define private fastcc i32 @archx_leaf() {
entry:
  ret i32 1
}
define private void @archx_dead_helper() {
entry:
  call void @archx_also_dead()
  ret void
}
define private void @archx_also_dead() {
entry:
  ret void
}
define private i32 @archx_fn_1_user_private() {
entry:
  ret i32 2
}
@.used = private constant [1 x i8] zeroinitializer
@.fmt.ref = private global ptr @archx_global_ref
define private i32 @archx_global_ref() {
entry:
  ret i32 0
}
@.fmt.dead = private unnamed_addr constant [4 x i8] c"%s\0A\00"
@.err.live = private unnamed_addr constant [2 x i8] c"x\00"
@.fmt.ref = global ptr @.err.live
"#;
        let pruned = prune_dead_private_helpers(ir);
        assert!(pruned.contains("@archx_live"), "{pruned}");
        assert!(pruned.contains("@archx_leaf"), "{pruned}");
        assert!(!pruned.contains("define private fastcc i32 @archx_dead_helper"), "{pruned}");
        assert!(!pruned.contains("define private void @archx_also_dead"), "{pruned}");
        assert!(pruned.contains("@archx_fn_1_user_private"), "{pruned}");
        assert!(pruned.contains("@archx_global_ref"), "{pruned}");
        assert!(!pruned.contains("@.fmt.dead"), "dead runtime global removed:\n{pruned}");
        assert!(pruned.contains("@.err.live"), "globally referenced runtime global kept:\n{pruned}");
    }
}
