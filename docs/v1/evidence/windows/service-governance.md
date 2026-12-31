# 服务治理 · Windows 目标

2026-12-31，Rust 起点 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f` 加工作区。以[平台前审](../../reviews/governance-platform-pre.md)的 GP01–GP21 为范围。宿主为 macOS arm64。Windows 只有交叉检查及独立夹具证据，没有在 Windows 桌面启动服务。详见[分项索引](../macos/service-governance/README.md)。

## 编译范围

四个模块 crate 分别提供 Consul、etcd、R-Nacos 和 Temporal 的两个独立服务。Rust 1.100.1、x86_64-pc-windows-gnu 标准库，原生编译器使用 Zig Windows GNU 目标。将相同源码复制到单独构建目录，关闭增量和开发调试信息。以下四组退出码均为 0。在相对 SQLite 工作目录修复后，以及空白 PID、PE 架构枚举和 ZIP 子模块调整后，分别从干净的独立构建目录再次执行以下四组，退出码均为 0。前台 SIGINT 恢复、挂起面板和 Linux /proc 验证仅在适用平台编入。

```sh
cargo check --target x86_64-pc-windows-gnu --offline --locked -p flyenv-application --test service_governance --test service_governance_archives --keep-going
cargo check --target x86_64-pc-windows-gnu --offline --locked -p flyenv-application -p flyenv-consul -p flyenv-etcd -p flyenv-rnacos -p flyenv-temporal --lib --keep-going
cargo check --target x86_64-pc-windows-gnu --offline --locked -p flyenv-consul -p flyenv-etcd -p flyenv-rnacos -p flyenv-temporal --all-targets --keep-going
cargo check --target x86_64-pc-windows-gnu --offline --locked -p flyenv-platform -p flyenv-core --lib --tests
```

整库扩至 flyenv-application 的全部单元测试时，原有 `settings/language.rs:437` 引用了 `std::os::unix::fs::symlink`。未调整无关语言测试。未执行 Windows 完整 runner、安装程序或系统命令。

## 正式分发物与平台条件

宿主机以 `FLYENV_WINDOWS_ARCHIVES="$WINDOWS_DIR" cargo test --offline --locked -p flyenv-application --test service_governance_archives -- --include-ignored --nocapture` 运行两项测试。校验真实 Windows 包的文件结构和 PE 架构，检查 etcd 附属程序以及 Temporal 的 SQLite 模板，拒绝错误机器类型及 DLL。以下摘要为本次文件记录，并未向运行时增加远端摘要请求。

```text
17d419b78357d34d04e2008bf0e12e490c681d657c546abdaadc12ed89e1dcc4  ./consul-2.1.1.zip
48c4cf4a13823cef7715c13de14e1709c555476c3eb5d47944fcb942ee926b4b  ./etcd-3.7.5.zip
ab17e1ecde464ccb7fd9117fa4855edf641172fd8269bc70def2a7030c8dfc52  ./rnacos-0.8.10.zip
5eb465b263e45678e8406ea76dc67b778b575670d2d27f07695f26d098a13a14  ./temporal-1.33.0.zip
73d53064380794bf3e411bc5e378be64988314114c0c09bcf4bdd637bf57e8cb  ./temporal-cli-1.11.0.zip
```

`nsh test tests/ui/GovernancePlatform.test.tsx` 以 Windows 和 Linux 参数运行两例。检查服务治理的注册、来源和菜单。另用 `node --experimental-transform-types --test tests/architecture/governance-controls.mjs` 检查控制器分支。此处不能据此判定 Windows 字体、鼠标命中、任务栏或系统环境变量已生效。

## 实机复验

使用全新 Windows 普通用户和可写的独立桌面数据根。运行上方 application 的两项集成目标，在指定压缩包目录下用 `FLYENV_GOVERNANCE_DIST` 选择实包。真实验证安装路径含空格、重解析点拒绝、Job 退出与重启、PID 文件和监听归属、同名外部进程存活、旧目录排除后文件保留、PATH 和别名重开。用中文深色和英文浅色分别走服务、版本、配置、日志、菜单删除与网页。对照 [GP 清单](../../reviews/governance-platform-pre.md)补录截图和系统结果。
