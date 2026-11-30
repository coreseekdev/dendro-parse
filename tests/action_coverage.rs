//! 维护门：所有带上游 C 动作的规则必须在 `actions.rs` 中被显式处理
//! （或显式列入 unsupported 分支）。上游语法升级 + regen 后若有新动作未移植，
//! 本测试立即失败并列出规则，而不是等到运行期才 `Unsupported`。
//!
//! 说明：以源码引用（`r::R_xxx`）作为“已处理”判据；动作正确性仍由 dialect 语料/
//! 差分/重建 e2e 保证。

use dendro_parse::slt::rules_gen::RULE_C_ACTION;

fn rule_const_names() -> Vec<Option<String>> {
    let src = include_str!("../src/dialect/slt/rules_gen.rs");
    let mut out: Vec<Option<String>> = vec![None; RULE_C_ACTION.len()];
    for line in src.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("pub const R_") else {
            continue;
        };
        let Some((name, tail)) = rest.split_once(':') else {
            continue;
        };
        let Some((_, value)) = tail.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_end_matches(';').trim();
        if let Ok(idx) = value.parse::<usize>() {
            if idx < out.len() {
                out[idx] = Some(format!("R_{name}"));
            }
        }
    }
    out
}

#[test]
fn every_upstream_action_rule_is_referenced() {
    let names = rule_const_names();
    let actions = include_str!("../src/dialect/slt/actions.rs");
    let mut missing: Vec<String> = Vec::new();
    let mut total = 0usize;
    for (idx, action) in RULE_C_ACTION.iter().enumerate() {
        if action.trim().is_empty() {
            continue;
        }
        total += 1;
        match &names[idx] {
            Some(name) => {
                let needle = format!("r::{name}");
                if !actions.contains(&needle) {
                    missing.push(format!("#{idx} {name}"));
                }
            }
            None => missing.push(format!("#{idx} <missing const>")),
        }
    }
    assert!(total > 0, "RULE_C_ACTION table unexpectedly empty");
    assert!(
        missing.is_empty(),
        "{} upstream action rules are not referenced in actions.rs (regen changed the grammar?):\n{}",
        missing.len(),
        missing
            .iter()
            .take(30)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn rule_tables_are_consistent() {
    use dendro_parse::slt::rules_gen::RULE_TEXT;
    assert_eq!(RULE_TEXT.len(), RULE_C_ACTION.len());
    let names = rule_const_names();
    assert!(
        names.iter().all(|n| n.is_some()),
        "rules_gen is missing constants for some rule indices"
    );
}
