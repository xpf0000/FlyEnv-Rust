# PostgreSQL · PG-VECTOR

macOS arm64，PostgreSQL 17.10，基准 FlyEnv `c39c72df`，Rust 起点 `d5928595`，实现 `6703eda1`。适用代码为本次迁移的 `crates/modules/postgresql/src/extension.rs`、模块注册、终端管理与 `src/modules/PostgreSQL/Extension.tsx`。仅测临时前缀，无 sudo，不写 Homebrew。

- **PG-VECTOR.SQL · PASSED，真实 OS 加隔离路径适配**。独立运行模块中的 BUILD 和测试 pg_config 包装器，使用 `sandbox-exec` 禁止写 `/opt/homebrew`。从 GitHub 按 v1.0.0 克隆，检出并核对 `5ffa949c3f286ec8fe3b37ec4c17dd24d2522afc`。PGXS 使用真实 17 头文件与工具的副本，安装生成临时 `lib/vector.dylib`、`share/extension/vector.control`、SQL 与头文件。Clang 报未知选项 `-Wno-format-truncation`，构建退出 0。
- 验证步骤为临时 `initdb -U root --locale=C --auth-local=trust --auth-host=reject`，`pg_ctl` 启动时 `-k <临时根> -h '' -p 35433`。把安装所得 `vector--1.0.0.sql` 的 MODULE_PATHNAME 替换为临时绝对路径 `<临时根>/lib/vector` 并移除 psql 前导退出指令，`psql -Xq -v ON_ERROR_STOP=1` 执行后 `SELECT '[1,2,3]'::vector <-> '[4,6,3]'::vector` 得 5。停机确认 `server stopped`，退出 0，删除临时根。未在系统实例执行 CREATE EXTENSION。
- 行为适配自 `ServiceManager/EXT` 与 `PostgreSql/Extension/setup.ts`、`Postgresql/index.ts::fetchLastedTag`。原版菜单在 PATH 与别名之后，复用原生行菜单的动作槽会显示在它们之前。沿用下载图标及中英提示，增加明确确认。安装时按 GitHub 最新标签缓存 24 小时，回退 v0.7.4，缓存同时绑定提交，代理沿用宿主 HTTPS_PROXY。PG_CONFIG 绑定行对应目录与版本。私有工作目录由托管 PTY 持有，完成、取消或失败随会话释放。任务中重开只接回本行，确认后重查文件。系统目录不可写时保留实际 make 错误。未验证真实系统提权、跨平台和系统包修改。

## 生产模块与受管终端

```sh
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="$(mktemp -d)" CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=4
cargo +1.100.1 test --locked -p flyenv-postgresql extension -- --include-ignored --nocapture
```

**PG-VECTOR.PROBE、PG-VECTOR.PTY · PASSED**。首轮 PATH 误用 MacPorts Rust 1.86 导致依赖拒绝，切换 rustup 1.100.1 后测试闭包缺 bool 类型，补类型后用独立构建目录避免共享 runner 锁争用。代码 blob `8982701a094afd7f6d2b4ee9fff6c5859b003934` 上 2/2 通过，退出 0。验证标签语法、有效缓存以及四种文件位置。真实扫描复制的 PostgreSQL 工具，首次状态为未安装，调用模块安装与重连接回相同 PTY。实际触发回退 v0.7.4，核对 `103ac50f1a90b47a72003e8e8628a55ec372f202`，终端退出 0，确认安装状态，重复安装被拒绝。

**PG-VECTOR.LATEST · PASSED**。缓存写失败新增诊断，针对性复测同一构建参数下的 `cargo +1.100.1 test --locked -p flyenv-postgresql extension_build_in_private_prefix -- --ignored --nocapture`。代码 blob `76d0b3ba701fc06a59b3b523a61f21456d1141dd`，实际解析 v1.0.0、核对提交并通过 PTY 全部检查，1/1，退出 0。两次临时目录均回收，系统 `/opt/homebrew/share/postgresql@17/extension/vector.control` 仍不存在。测试没有覆盖真实代理服务器、写入缓存失败注入或 AppKit 点击。
