# 语言项目新增授权的 Rust 回归

macOS arm64，Rust 1.100.1。依据[独立前审](../../reviews/project-license-pre.md)对照原版 `c39c72d`。原生基线 `7aad033`，实现树 `ffcbbea`，行为 `language.project-license`。仅使用临时 HOME、FLYENV_POC_HOME 和测试目录，保留既有 CARGO_HOME 与 RUSTUP_HOME。测试使用仓库已有 synthetic 签名、模拟设备身份和 AppContext 正常路由。未使用真实许可证、账户或用户项目。

`cargo test --offline --locked -p flyenv-application --lib licensing::project_tests -- --nocapture` 在仅加回归时退出 101。有效测试凭据激活后新增第四项仍收到 license，许可目录已有无主文件时也误报 license，预期 ownership。接入已有 Authority 后，两项回归通过。同一测试二进制仅选 `licensing::project_tests` 连续复跑 8 轮全部通过。

- Node、Python、Go、Java、Bun 和 Deno 分模块登记。混合服务和非服务，前三项成功，第四项拒绝且修订未变。激活后六模块均可直接添加第四项，过期修订返回 conflict。重开后继续新增。替换临时凭据为无效内容后立即拒绝下一项。
- 移除临时凭据后所有已有项目保留，可改备注、切换服务属性、排序和删除。四项减为三项仍受限，减至两项后可再次新增。工作目录保持空白。
- 许可目录归属异常不影响前三项及既有项目编辑。额外新增保留 ownership，伪造请求顶层 active 返回 argument。登记和无主文件均未改动。

以下定向命令共 25 项通过，包含授权 11 项、相关应用集成 8 项、端口读取 3 项、模块回归 3 项。

```sh
cargo test --offline --locked -p flyenv-application \
  -p flyenv-js-runtime -p flyenv-node -p flyenv-core \
  --lib --test node_projects --test project_actions --test license_storage_failure --test wire \
  --test selected --test projects --test static_packages -- \
  licensing:: language_projects::stored_ports_tests revisions_bind project_limits_and \
  move_full_list gated_creation serialize_bridge_contracts dependencies_use_the_confirmed \
  admission_is_catalog_scoped project_environment_ directory_terminal_and_editors editor_extension_
```

`cargo fmt --all -- --check`、`git diff --check`、架构检查及其负例、迁移检查及 7 个负例均通过。独立树运行迁移检查时使用 `--original` 指向固定原版。ohmyrust doctor 无阻塞，deps 通过。audit 在基线和本次均退出 2，均有 89 个错误、26 个警告，composition.rs 既有文件长度警告由 889 行增至 901 行。未执行全仓严格质量门。本记录仅覆盖 Rust，界面路径、视觉状态及真实发行凭据需单独验收。
