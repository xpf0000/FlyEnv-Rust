# AI Memory 与专属进程的隔离验证

macOS arm64，FlyEnv c39c72d。只用合成记录、合成授权与临时 HOME。[前审](../../reviews/ai-memory-pre.md)和[独立后审](../../reviews/ai-memory-engine-post.md)。后审后补了跨范围排队、可信根检查和完整包的应用层测试。

```sh
cargo build --offline --locked -p flyenv-plugin-worker
export FLYENV_TEST_WORKER_BIN="$CARGO_TARGET_DIR/debug/flyenv-plugin-worker"
export FLYENV_TEST_MEMORY_ARCHIVE="$(cd ../FlyEnv && pwd)/dist/plugins-release/ai-memory-0.1.5.flyenv-plugin"
cargo test --offline --locked -p flyenv-plugin-worker
cargo test --locked --offline -p flyenv-application --lib -- --include-ignored plugins:: licensing::market_flow
../FlyEnv/node_modules/.bin/tsx tests/parity/ai-memory-record/compatibility.mjs ../FlyEnv "$FLYENV_TEST_WORKER_BIN"
cargo clippy --offline --locked --no-deps -p flyenv-plugin-worker --tests
python3 scripts/check-architecture.py --runtime
python3 scripts/check-architecture.py --self-test
CARGO_NET_OFFLINE=true python3 -B scripts/test-archive-macos.py --app "dist/a86-release/FlyEnv Native PoC.app" --worker "$FLYENV_TEST_WORKER_BIN"
```

- 30 项引擎测试与 5 项真实进程测试通过。覆盖校验、排序和分页、回执、历史及删除恢复、组合范围排队、目录替换与旧缓存失效、锁冲突、异常退出、别名重开、上级项目候选和显式创建。未指定 CARGO_TARGET_DIR 时将二进制路径替换为仓库 target/debug 下的文件。
- 宿主 43 项通过，含 10 项进程生命周期。回环目录实际下载安装本地官方包，Rust 只使用自己的适配器，未运行归档中的 JS。已验惰性打开、写入、禁用拒绝、重启、原版同版重装、清单篡改拒绝、卸载后保留数据。应用关闭先关进场，再等待进程实际退出。独立后审发现的超 1 MiB 回复已扩大专用回复上限。
- 双向脚本两组通过。原版初写两版，Rust 重放并写第三版，原版读回，再由 Rust 删除并在原版核对无正文回执。另一组以原版中断的删除开始，验证重开恢复。原版分项回归包括 13 项进程、33 项记录及删除、13 项校验及检索、23 项范围及映射。2,526 组合成校验结果一致。
- 架构、负例、引擎 Clippy 通过。归档脚本使用旧 NSH 应用的临时副本及新调试进程。签名深验、解压后启动、39 项进程依赖并入 445 项总表、拒绝无效进程且保留已有 ZIP 通过。没有更改现存发行物。

普通侧栏、维护、工具动态注册、审批与审计、真实发行版尚待验收。保留原版限制，大型合并范围下的游标可能超出原版输入上限。原版仓库内 registry 对应 URL 为空，未将回环测试解释为线上可下载。
