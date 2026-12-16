# AI Memory 原生入口与 MCP 验证

2026-12-16，macOS arm64，FlyEnv c39c72d。参见[原版 62 个状态](original/ai-memory/README.md)、[NSH 截图](ai-memory/)、[视觉复核](../../reviews/ai-memory-visual.md)、[页面复核](../../reviews/ai-memory-page-post.md)、[插件 MCP 复核](../../reviews/plugin-mcp-post.md)和[存储与恢复](ai-memory-engine.md)。

```sh
export FLYENV_TEST_WORKER_BIN="${CARGO_TARGET_DIR:-$PWD/target}/debug/flyenv-plugin-worker"
export FLYENV_TEST_MEMORY_ARCHIVE="$(cd ../FlyEnv && pwd)/dist/plugins-release/ai-memory-0.1.5.flyenv-plugin"
cargo build --offline --locked -p flyenv-plugin-worker
cargo test --locked --offline -p flyenv-application --lib -- --include-ignored plugins:: licensing::market_flow
cargo test --locked --offline -p flyenv-application --lib -- composition::mcp admission::tests
cargo test --locked --offline -p flyenv-mcp --lib
node tests/parity/mcp-catalog/compare.cjs
node tests/ui/verify-plugin-market-controller.mjs
python3 scripts/check-wire.py --write --self-test
python3 scripts/check-architecture.py --runtime
python3 scripts/check-architecture.py --self-test
nsh check
nsh test tests/ui/Mcp.test.tsx --target macos
OUT="$(mktemp -d)"
python3 -B tests/ui/verify-ai-memory.py --screenshots-dir "$OUT"
python3 -B tests/ui/verify-ai-memory-calls.py --screenshots-dir "$OUT"
```

## 安装与调用

- 宿主 56 项通过，MCP 与准入 26 项通过，MCP 库 13 项通过。一次 HTTP 非法报文测试遇到连接重置，随后 15 次重跑均未复现。将该测试的小请求合并成单个缓冲写入，保留完整响应和状态断言，修订后 13 项通过。内置 18 工具与原版目录一致。市场控制器 45 个模拟请求，NSH MCP 8 项，跨桥 64 个类型及 494 个方法，架构与负例均通过。Clippy 仍报告 tests/wire/ai_cli.rs 既有多余借用。
- market_flow 子进程用独立 HOME、合成许可、回环官方源与真实 0.1.5 归档。目录可在 HTTP 停止时查询，只有显式启用的工具进入协议列表。覆盖错误入参先拒绝、取消写入、停用及重启后过期的始终允许、下一次仍弹窗、正常授权成功和卸载保留数据。损坏安装状态时 UI 目录刷新失败，不能派发工具。相对原版的授权收紧是旧弹窗不能给新安装保存自动允许。
- 校验器只匹配固定可信清单的五种 schema。独立探针在 1463 组输入上与原版 SDK Ajv 结果一致，373 接受、1090 拒绝。原版与移植版会话投影的 24 组结果除时间戳外相同。复核覆盖五个工具以及更新、删除冲突和回执重放。持久日志不写原始参数或记忆正文。当前无会话 HTTP 客户端未报告身份时以空值表示。
- 规则安装与 MCP 客户端变更分开。将准备阶段的 URL 与令牌作为可选预期值，写入前与当前配置核对。两者缺一或已变化即拒绝，未传预期值的既有调用仍读当前配置。所有测试请求均限于独立临时数据，无用户配置改写。

## 窗口

- UI 用已核对的正式清单、空脚本入口和独立安装记录，实际运行应用内原生适配及真实 worker。英文浅色 1200×800、中文深色 900×800 各有 27 张业务状态和 2 张真实回环调用状态。截图与模拟请求、真实宿主安装和写入测试的证据分开使用。
- 首次加载、手动保存并重开、项目范围、浏览及详情、搜索、编辑与验证、删除取消、接入预览、维护、损坏记录与刷新恢复。连接预览只用不可用的固定样例令牌，不启动服务。调用专项用随机令牌和独占回环端口，实际验证工具组、权限过滤、非空表、刷新与详情、跨页保留和退出释放。未截取令牌面板。
- 首轮空表同时出现请求失败。补齐 diagnostics 并增加错误条不存在断言后，两种语言初次读取和刷新均通过。未知写入结果和图形上下文丢失尚无相同状态截图，NSH 使用 Canvas 绘制，动态帧率和原版 WebGL 辉光仍有差异。删除失败后直接切换记录、原生备份恢复和规则保存面板仍需实窗复验。
