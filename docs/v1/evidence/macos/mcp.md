# MCP 隔离验证

macOS arm64，固定原版 c39c72d。[原版 76 张 Electron 实拍和审批断言](original/mcp/README.md)。运行均使用临时应用目录、合成令牌和隔离 HOME。回环监听使用可用端口。端口冲突由同一测试预先绑定后释放。没有接管占用默认端口的进程。

| 命令 | 实测范围 |
| --- | --- |
| node tests/parity/mcp-catalog/compare.cjs | 18 个原版工具的定义、排序、资源、默认工具、风险策略与旗标。 |
| FLYENV_REFERENCE_SDK="$PWD/../FlyEnv/node_modules/@modelcontextprotocol/sdk" node --test crates/modules/mcp/tests/stdio.test.mjs | 4 项通过，Node 24.14.0 与真实 SDK 1.32.0。正式包内独立重验仍待执行。 |
| cargo test --offline --locked -p flyenv-mcp --lib | 13 项通过。回环 POST、SSE、断连和释放端口、来源、上传及批次撤权、配置重开、脚本身份和嵌套敏感字段。 |
| cargo test --offline --locked -p flyenv-application --lib -- composition::mcp ownership_snapshot_waits_through_a_restart_gap admission::tests | 27 项通过。已实测 MCP 适配、目标版本、文件、站点修订、首站联动、失效缓存、并发停止和关停准入。 |
| cargo test --offline --locked -p flyenv-对应包 --lib managed_files_ | 下方 31 个受影响包分三组仅执行路径查询的 32 项测试，均通过。 |
| python3 scripts/check-wire.py --write --self-test | 63 个类型和 494 个模块方法。MCP 子进程实际请求回环服务，覆盖工具禁用、失效审批、取消、一次、永久、令牌重生和 Claude Code 合成文件。其余模块只取契约要求的样本。 |
| nsh test tests/ui/Mcp.test.tsx --target macos | 8 项通过，含队列、分组、片段、IPv6、去重与过期快照。 |
| python3 -B tests/ui/verify-mcp.py --screenshots-dir "$OUT" --language en | 1200 × 800 英文浅色和 --language zh 的 900 × 800 中文深色真实窗口通过。运行中字段锁定、六个 HTTP 片段、stdio 实际脚本、工具、审批、追加及清空日志。审批另经真实 HTTP 调用不可解析的测试旗标，检查取消、单次和永久后的响应、持久化；无真实服务启停。 |
| python3 scripts/check-architecture.py --runtime 和 --self-test | 运行时与负例均通过。TypeScript --noEmit 与 flyenv-mcp 的 Clippy --all-targets --no-deps -- -D warnings 通过。 |

路径查询复现时给每个包添加 -p flyenv- 前缀。第一组 nginx apache caddy php tomcat interpreters mysql-family postgresql mongodb redis clickhouse neo4j。第二组 consul elasticsearch etcd mailpit meilisearch memcached minio qdrant rabbitmq rnacos rustfs temporal typesense zincsearch。第三组 cliproxyapi n8n ollama numa pure-ftpd。测试覆盖查询本身的只读性。部分模块首次初始化仍按原有构造流程创建其默认配置。

[后审待办](../../reviews/mcp-post.md)列出未覆盖项。此记录仅证明已运行路径。

服务入口共享锁和退出准入改动额外执行 cargo test --offline --locked -p flyenv-application --test config_restart -- --ignored --exact saved_restarts_preserve_the_owned_master_boundary_on_stop_failure_and_shutdown。真实 Nginx、临时配置和动态回环端口，1 项通过。nsh check 通过。

补拍在上述同一脚本增加 --site-tools，定位 delete_site，切换后重读临时配置，恢复原值，不发送站点删除操作。[截图与 SHA-256](mcp/sha256.txt)。
