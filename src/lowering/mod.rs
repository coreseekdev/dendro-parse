//! Dialect AST → `dendro-ir` SSA lowering (C2=B: 中立方言 IR).
//!
//! 本模块把 grammar-owned 方言 AST 直接降级到 `dendro-ir`（不经过 sqlparser，
//! 也不依赖 dendro-sql）。当前落地 SQLite（P0）；PG/MySQL 随上游 P1/P2 接入。
//!
//! 纪律：方言专有信息不丢；不支持形态显式 `Unsupported`（带 source position），
//! **绝不静默错译**。

pub mod sqlite;

pub use sqlite::parse_sqlite_to_ssa;
