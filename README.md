# dendro-parse

Dendro grammar-owned SQL parsers——基于上游规范语法（pg | mysql | sqlite 的 .y/.l）一步到位生成 Rust 解析器（goyacc/pg_query.rs 模式）。

架构与阶段账本见 docs/（HANDOFF/PROGRESS/DEVIATIONS）；ADR 见上游 [dendro](https://github.com/coreseekdev/dendro) docs/DESIGN-catalog-statement-ir.md §8。

维护（生成物 vs 手写物、上游升级 SOP、门禁）：见 `docs/MAINTENANCE.md`。
