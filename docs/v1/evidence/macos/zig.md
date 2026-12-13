# Zig 的版本管理与多实例项目

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，macOS arm64。[源码和历史断言](../../modules/zig.md)、[原版窗口](original/runtime-pages/README.md)、[独立复核](../../reviews/zig-post.md)。测试使用临时 HOME、项目根与数据根。STABLE 和 DEV 分别指向解开的正式、开发版 zig，项目调用 version 后执行前台 sleep，不触发构建。

```sh
cargo test --locked --offline -p flyenv-interpreters --test zig -- --include-ignored --nocapture
python3 -B tests/ui/verify-zig-projects.py --zig "$STABLE" "$DEV" --screenshots-dir "$OUTPUT"
python3 -B tests/ui/verify-zig-static.py --screenshots-dir "$OUTPUT"
```

## 版本与文件

2026-12-13，第一条命令三项通过，78.09 秒。上游 FlyEnv 返回两条。每个安装都先核对官方对应架构的 URL、版本和 SHA-256，解开到专属临时目录后检查 zig version 和 lib/std/std.zig。两个归档的内容均超过普通 xz 路径的一万项，只有无链接的工具链路径使用 32,768 项，解压总量仍限 512 MiB。

| 版本 | 实收字节 | SHA-256 |
|---|---:|---|
| 0.17.1 | 54001240 | 75f1bc7a1e9852f17ec9a0c1895f767c4ec56d46bc8a834920eece1d0359dd8d |
| 0.18.0-dev.1708+99ab0934a | 54874636 | 05d3de6ab527bf8624ac2ef78ad9d167c0e2552497a70844189f96c988912f01 |

损坏缓存触发重取，16,129 字节时取消并关闭，未留下目标和坏缓存。另一次于解压阶段取消，未发布，校验过的归档保留。两版重开再安装均传输 0 字节包体，仍需网络确认摘要。未授权的目录链接没有触发外部探测。目录外版本、伪身份和运行中卸载均被拒绝，停止后相同身份可卸载。开发版全串保存在项目绑定，排序按点分数值前缀。自定义后缀可本地使用，拒绝拿它拼接上游地址。重开命中一次探测，文件变化后重测，失败连续两次重试。

## 正式窗口

[中文项目](zig/zh-zig-list.png)对照[原版](original/runtime-pages/original-zh-zig-list.png)，[英文菜单](zig/en-zig-menu.png)、[六列服务](zig/zh-zig-service.png)、[双项目](zig/en-zig-running.png)及[日志](zig/en-zig-log.png)。[下载表](zig/zh-zig-static.png)、[Homebrew](zig/en-zig-homebrew.png)、[MacPorts](zig/zh-zig-macports.png)的 0.15.2 和 0.14.1 为对照夹具，不写系统管理器。勾选依据临时安装与当前环境，无虚构回执。英文浅色 1200×800、中文深色 900×800，原版最小宽度以内不另行扩展。

## 待联验

原版 AppDir 的迁移与回滚、MCP 和真实系统管理器写操作仍需各自验收。目录只列 FlyEnv 返回的版本。master 滚动后旧开发版可能不再出现在静态表，现有本地版本仍按安装扫描处理。

项目窗口复跑 12 段成功。版本和工作目录由各自的命令核对。开发版 PID 22224 重启后为 22479，稳定版 22229 未变，退出时均回收。冷启动未进模块先从侧栏启动，两进程为 22559、22563，停止并核实进程和启动文件已回收。

静态窗口复跑 5 段成功。[真实目录](zig/zig-live-list.png) → [下载](zig/zig-downloading.png) → [安装](zig/zig-installed.png) → [受管行](zig/zig-managed.png)。在线下载的 0.17.1 包 SHA-256 与回执及上表一致。关窗后同一根目录通过无监听 HTTPS 代理重开。[取消删除](zig/zig-removal.png)后可执行文件仍在，再次[确认删除](zig/zig-confirmed.png)后受管目录消失，[列表空态](zig/zig-removed.png)已显示，缓存仍在。

## 联合回归

macOS arm64，以下命令退出 0。Cargo 采用锁定的离线依赖，模块测试中的手动项以上面的单独实测为准。

```sh
cargo test --locked --offline -p flyenv-shared --lib archive
cargo test --locked --offline -p flyenv-core --lib package_manager::catalog
cargo test --locked --offline -p flyenv-interpreters
cargo test --locked --offline -p flyenv-node --lib
cargo test --locked --offline -p flyenv-js-runtime
cargo test --locked --offline -p flyenv-application --lib --test interpreter_projects --test project_actions
cargo clippy --locked --offline -p flyenv-application -p flyenv-core -p flyenv-shared -p flyenv-interpreters -p flyenv-module-api --all-targets -- -D warnings
cargo fmt --all --check
python3 scripts/check-architecture.py --runtime
python3 scripts/check-architecture.py --self-test
python3 scripts/check-wire.py --write --self-test
node --experimental-transform-types tests/architecture/scheduling.mjs
tsc -p . --noEmit
nsh check App.tsx
python3 -B scripts/verify-redis.py --screenshots-dir "$OUTPUT/redis"
python3 -B scripts/verify-workflow.py --screenshots-dir "$OUTPUT/nginx"
python3 scripts/check-migration.py --original ../FlyEnv --self-test
```

archive 4、catalog 37、Node 19、application 18+1+5。协议 63 DTO/枚举、220 方法。Redis 在并行 HTTP 200 时返回 PONG，timeout 23，停止 Nginx 后 Redis 仍响应。Nginx 工作流四段 8.2、3.8、32.3、10.3 秒，已核配置落盘、正文、日志和重开。NSH 测试环境有字体和窗口服务器空图警告，截图取自应用进程渲染。ohmyrust doctor 与 deps 退出 0，audit 退出 2，91 个错误、69 个警告，与上次总量相同。

`ohmyrust gate --cwd "$PWD" --strict --json` 退出 2。fmt 与 Clippy 通过。test 在 120 秒达上限，deny 在 90.5 秒后报告 RustSec 数据库拉取失败，machete 仍有未用依赖，静态审计未过。这轮没有把全量测试列为通过。
