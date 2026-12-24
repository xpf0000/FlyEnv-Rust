# Tomcat Homebrew 查询变更的 L2 对照

仅 Tomcat 选择 VersionedSearch。MariaDB 正式注册 crates/modules/mysql-family/src/lib.rs 中仍为 IndependentVersions。原版 Mariadb/index.ts 的 brewinfo 先放入 mariadb，查询版本配方后合并。旧行为记录的真实双源与 PTY 验收不改。

macOS arm64。以 git archive b8ab77d7 取 Rust 工程，仅追加本次 independent_versions_still_queries_the_base_even_when_search_fails 测试，cargo test --locked -p flyenv-core --lib independent_versions_still -- --nocapture 通过 1/1。再在同提交加下列四个文件的副本验证。cargo test --locked -p flyenv-core --lib package_manager::catalog -- --nocapture 通过 45/45。以下两条均来自实际基线和增量的同一组断言。命令由临时可执行文件记录，不调用系统包写入。其它模块仅核对本变动实际触及的查询分支。ExactSearch 两项测试仍校验名称和来源，Bun 与 Deno 未选择新分支。

本次增量 Git blob 标识

- crates/core/src/package_manager/catalog/brew.rs c261ce673f9c00807320a2d09e38e6eeca910c1d
- crates/core/src/package_manager/catalog/tests.rs 8b57c0f0cfa6056e6286a482a84ee62b4e94c3f7
- crates/module-api/src/package_catalog.rs caac3799eb5f98bf8f71345cfbb024fb1f9fb0be
- crates/modules/tomcat/src/lib.rs e0ab17468e636842366621a3ce8bff8f83a64604

PARITY module.mariadb mariadb.packages mariadb.packages.brew.forward b8ab77d7fb333a784fcee48b17b461a9c6fe7385 仅搜得 mariadb@11.8 时 info --json --formula mariadb mariadb@11.8，结果为两行

PARITY module.mariadb mariadb.packages mariadb.packages.brew.reverse b8ab77d7fb333a784fcee48b17b461a9c6fe7385 搜索为空或退出 7 均仅 info --json --formula mariadb，无写命令，退出 7 保留一条 managerFailed 警告
