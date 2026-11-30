//! P0（C2=B）SQLite sltAST → dendro-ir lowering（dendro-parse 侧）。
//!
//! 本文件只做**自包含**断言（verify + 形状/属性 + 显式 Unsupported）；
//! 与 v1 `parse_batch`+`build_plan` 的差分奇偶仍留在 dendro-sql（需要 sqlparser）。
//! 支持子集与 dendro-sql `sqlite_frontend` 对齐；不支持项必须响亮。

use dendro_ir::{verify, Attr, Module, Operation, ValueId};
use dendro_parse::lowering::sqlite::parse_sqlite_to_ssa;

fn lower(sql: &str) -> (Module, ValueId) {
    let (module, root) =
        parse_sqlite_to_ssa(sql).unwrap_or_else(|e| panic!("lower failed for `{sql}`: {e}"));
    verify(&module).unwrap_or_else(|errors| panic!("SSA does not verify for `{sql}`: {errors:?}"));
    (module, root)
}

fn op_names(module: &Module) -> Vec<&str> {
    module.ops.iter().map(|op| op.name.as_str()).collect()
}

fn strip<'a>(op: &'a Operation, key: &str) -> &'a str {
    match op.attrs.get(key) {
        Some(Attr::Str(v)) => v,
        other => panic!("expected Str attr `{key}`, got {other:?}"),
    }
}

fn find<'a>(module: &'a Module, name: &str) -> &'a Operation {
    module
        .ops
        .iter()
        .find(|op| op.name == name)
        .unwrap_or_else(|| panic!("missing op `{name}` in {:?}", op_names(module)))
}

#[test]
fn select_star_lowers_to_scan_project() {
    let (module, _root) = lower("SELECT * FROM t");
    assert!(op_names(&module).contains(&"std.scan"));
    let project = find(&module, "std.project");
    assert_eq!(project.attrs.get("wildcard"), Some(&Attr::Bool(true)));
}

#[test]
fn projection_names_and_aliases() {
    let (module, _root) = lower("SELECT abs(x), t.id, y AS n FROM t");
    let project = find(&module, "std.project");
    assert_eq!(strip(project, "names.0"), "abs(x)");
    assert_eq!(strip(project, "names.1"), "t.id");
    assert_eq!(strip(project, "names.2"), "n");
}

#[test]
fn where_comparison_and_null_test() {
    let (module, _root) = lower("SELECT * FROM t WHERE id = 1 AND name IS NULL");
    assert!(op_names(&module).contains(&"std.filter"));
    assert!(op_names(&module).contains(&"std.binary"));
    assert!(op_names(&module).contains(&"std.is_null"));
}

#[test]
fn group_by_aggregate_count_star_display() {
    let (module, _root) = lower("SELECT k, count(*) FROM t GROUP BY k");
    let agg = find(&module, "std.aggregate");
    assert_eq!(strip(agg, "aggs.0.func"), "count");
    assert_eq!(strip(agg, "aggs.0.display"), "count(*)");
    assert_eq!(agg.attrs.get("aggs.0.is_star"), Some(&Attr::Bool(true)));
}

#[test]
fn aggregate_count_distinct_display() {
    let (module, _root) = lower("SELECT count(DISTINCT x) FROM t");
    let agg = find(&module, "std.aggregate");
    assert_eq!(strip(agg, "aggs.0.display"), "count(DISTINCT x)");
    assert_eq!(agg.attrs.get("aggs.0.distinct"), Some(&Attr::Bool(true)));
}

#[test]
fn join_and_order_limit() {
    let (module, _root) =
        lower("SELECT * FROM a JOIN b ON a.id = b.id ORDER BY a.id DESC LIMIT 3");
    assert!(op_names(&module).contains(&"std.join"));
    assert!(op_names(&module).contains(&"std.sort"));
    assert!(op_names(&module).contains(&"std.limit"));
}

#[test]
fn unsupported_is_explicit() {
    for (sql, needle) in [
        ("SELECT * FROM t WHERE x IN (SELECT y FROM u)", "IN (SELECT"),
        ("SELECT count(*) OVER () FROM t", "window"),
        ("SELECT 1 UNION SELECT 2", ""),
        ("SELECT total(x) FROM t", "total"),
    ] {
        let err = parse_sqlite_to_ssa(sql)
            .err()
            .unwrap_or_else(|| panic!("expected `{sql}` to be rejected"));
        assert!(
            err.contains(needle),
            "error for `{sql}` should mention `{needle}`, got: {err}"
        );
    }
}

#[test]
fn empty_query_is_explicit_error() {
    assert!(parse_sqlite_to_ssa("").is_err());
}

#[test]
fn window_shapes_do_not_panic() {
    // 回归：此前 `WINDOW` 相关输入会 panic（窗口定义值 / 词法器空尾越界）。
    for sql in [
        "SELECT * FROM t WINDOW w AS ()",
        "SELECT count(*) FROM t WINDOW",
    ] {
        let r = std::panic::catch_unwind(|| parse_sqlite_to_ssa(sql));
        assert!(r.is_ok(), "parser/lowering panicked for `{sql}`");
    }
    // 命名窗口子句不被 P3a 支持：必须响亮失败（非 panic）。
    assert!(parse_sqlite_to_ssa("SELECT * FROM t WINDOW w AS ()").is_err());
}
