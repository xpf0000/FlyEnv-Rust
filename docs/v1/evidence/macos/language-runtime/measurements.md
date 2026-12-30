# 语言和运行时复现步骤

范围和配对图片见[入口索引](README.md)。在仓库根运行。以下命令里的 `D` 是新建的临时输出目录，`m` 是库存 ID 去掉 `module.` 后的后缀。`../FlyEnv` 需有固定提交及本地 Electron 依赖。NSH 窗口共用当前图形会话，按顺序运行。涉及系统面板、托盘和剪贴板时使用独立桌面会话。真实管理器和 SDK 通过独立副本或只读查询进入，不向日用用户目录安装软件，不输入管理员密码。

## 原版与实窗

```sh
export PATH="$HOME/.cargo/bin:$PATH" LC_ALL=en_US.UTF-8
export D="$(mktemp -d)" CARGO_INCREMENTAL=0
export FLYENV_POC_HOME="$D/app"
python3 -B tests/parity/original-renderer/language-runtime-probe.py --full --screenshots-dir "$D/vue"
python3 -B tests/parity/original-renderer/language-runtime-probe.py --full --empty-path --screenshots-dir "$D/vue-first"
python3 -B tests/parity/original-renderer/lang-projects-probe.py --screenshots-dir "$D/projects"
python3 -B tests/parity/original-renderer/lang-projects-probe.py --files-only --screenshots-dir "$D/files"
python3 -B tests/ui/verify-language-runtime.py --full --screenshots-dir "$D/windows"
```

- 原版项目抽屉的常规回放生成 36 张图。单独渲染配置、日志时分别得到左边缘 300、215，宽 900、645。两组选择器顶边 16，高 30。配置正文 62–740，日志 62–576。Native 整窗相同逻辑坐标，15 个项目入口分别核对。配置有五个操作，日志有三个。配置的更多操作和默认项按文件能力决定可用性。
- 已装表 16 个模块各以 3 种配置运行。无偏好、有效偏好、已失联路径分别比较保存前后数据。运行时将第一条测试命令临时移走，验证授权失败、没有落盘的 PATH 入口、顶部单条错误通知和恢复后重试。通知顶边 16，水平中心误差小于 1.5。英文手动关闭，中文等自动消失。实际全局安装可能改变首个有效项。侧栏图标尺寸、两端截图摘要和裁切区域存于相应目标报告的 `effects.icon`。
- 自定义目录宽 500，1200 宽时关闭按钮右沿为 850。800 宽时侧栏折叠到 45，宽窗口切换 45 与 280。项目空态和滚动视口的左右边界分别核对，不用额外空白替代未载入的列表。
- 公共进度条宽 179。在起点及仅收到首段、四分之一、完成时分别显示 0、0、25、100%，实测填充 0、0、44.5、179。归档命中时仅在安装阶段显示 100%，无效缓存不会把旧的完成值留给下一次下载。按 2 倍图像复跑，25% 的填充另一次为 45.0，差一个物理像素。Node 的[独立进度行](node/transfer.md)为 37/147.5。详见[进度测试](../../../../../tests/ui/verify-runtime-progress.py)和[缓存状态测试](../../../../../tests/architecture/runtime-archive.mjs)。

```sh
python3 -B tests/ui/verify-runtime-dispatch.py --screenshots-dir "$D/tray"
python3 -B tests/ui/verify-runtime-dispatch.py --groups --screenshots-dir "$D/groups"
python3 -B tests/ui/verify-runtime-progress.py --screenshots-dir "$D/transfer"
python3 -B tests/ui/verify-runtime-progress.py --node --screenshots-dir "$D/node-transfer"
python3 -B tests/ui/verify-runtime-bindings.py
python3 -B tests/ui/verify-language-list.py --screenshots-dir "$D/list"
for m in bun deno dotnet erlang flutter golang java node perl python roadrunner ruby rust swoole-cli zig
do
    python3 -B tests/ui/verify-node-project-files.py --module "$m" --screenshots-dir "$D/files-$m" || break
    python3 -B tests/ui/verify-runtime-file-panels.py --module "$m" --remember --overwrite --screenshots-dir "$D/panels-$m" || break
done
python3 -B tests/ui/verify-runtime-file-panels.py --module node --npmrc --remember --overwrite --screenshots-dir "$D/npmrc"
python3 -B tests/ui/verify-runtime-file-panels.py --module node --finder --screenshots-dir "$D/finder"
for m in node java gradle roadrunner swoole-cli
do
    python3 -B tests/ui/verify-runtime-pickers.py --module "$m" --screenshots-dir "$D/pick-$m" || break
done
```

- 托盘在主窗口隐藏后使用经典菜单。15 个项目模块分三批复用项目 ID，核对命令接收者、工作目录、环境、真实 PID、回环端口和停止回收。独立启动组对相同成员分别执行有效配置和含三个过期成员的配置。过期 ID、目录和服务标志被识别，显式 `continueOnFailure` 保留有效成员。分派测试用受控的回环响应程序，各解释器实际运行证据另按模块列出。
- 15 组配置文件选择和另存检查取消、导入后无修改、修订冲突保护、编辑保存、已有文件覆盖、下次打开目录。RoadRunner 多核一项专属配置。Node 另测用户 `.npmrc` 和 Finder 定位。Finder 选择状态只在 Node 实测。目录或文件差异以 [工作包](../../../modules/language-runtime.md) 为准。
- [已装表持久化](shared/bindings.md)分别用 Bash 和 Zsh 验证 16 个模块与 Maven。逐项验收用 `--module` 指定目标，每个目标有两次独立启动。无参整组首轮在重开 Deno 后等待悬停菜单和删除操作时超时。改用已有的点击菜单，将打开、删除拆成两次测试连接后，整组 17 项、34 个会话、170 组交互全部通过。单独的整窗脚本继续核对悬停入口。
- 实窗脚本见各模块的 `checks.md`。测试命令中的发行版本是本轮记录，在线版本和可用候选会变化。下面的 `FLUTTER`、`PYTHON`、`NODE_A`、`NODE_B`、`GO`、`RR`、`SWOOLE`、`PHP_BIN`、`MANAGERS` 分别为解压的 Flutter SDK 根、程序绝对路径和包含 pnpm 与 Yarn 的隔离目录。

```sh
python3 -B tests/ui/verify-runtime-services.py --python "$PYTHON" --screenshots-dir "$D/venv"
python3 -B tests/ui/verify-runtime-services.py --flutter "$FLUTTER" --screenshots-dir "$D/dart"
python3 -B tests/ui/verify-flutter.py --sdk "$FLUTTER" --screenshots-dir "$D/doctor"
python3 -B tests/ui/verify-flutter.py --sdk "$FLUTTER" --projects-only --screenshots-dir "$D/flutter-projects"
python3 -B tests/ui/verify-language-create.py --node "$NODE_A" --go "$GO" --python "$PYTHON" --screenshots-dir "$D/create"
python3 -B tests/ui/verify-node-scripts.py --node-a "$NODE_A" --node-b "$NODE_B" --manager-bin "$MANAGERS" --screenshots-dir "$D/scripts"
for m in erlang perl ruby
do
    python3 -B tests/ui/verify-erlang-catalog.py --module "$m" --screenshots-dir "$D/catalog-$m" || break
done
python3 -B tests/ui/verify-runtime-examples.py --samples ../FlyEnv/test --rr "$RR" --swoole "$SWOOLE" --php "$PHP_BIN" --screenshots-dir "$D/samples"
```

## 运行结果及边界

| 入口 | 本次实测 | 条件 |
| --- | --- | --- |
| NodeJS | 两个真实版本并行处理不同 HTTP 项目并分开停止。24.14.0 的 npm 与 npx 均为 11.9.0，corepack 为 0.34.6。npm-check-updates 18.3.1 并发峰值 8 | fnm、nvm 用独立默认值。受管脚本用 pnpm 10.28.1、Yarn 1.22.22 复测同名 `add`，不生成锁文件或 node_modules。外部终端的命令与受管终端分别审查 |
| Go、Python | Go 发行包安装、重新发现、删除及 GVM 1.26.2 与 1.26.5。Python 3.12、3.14 的项目分别解析各自 venv 及私有依赖 | Go Standard 在独立目录离线初始化。新建入口含 Node、Go、Python 和站点入口，切换、大小写查询、清空和重开 |
| Java、Maven、Gradle | Microsoft JDK 21.0.13.1、Maven 3.9.16、同版 Temurin 与 Zulu 21.0.8 的独立安装、探测与移除。Gradle 9.4.1 第一次收到 137878901 字节，重新安装命中缓存为 0 | 完整发行包放在独立目录。使用 [Temurin 资产](https://github.com/adoptium/temurin21-binaries/releases/expanded_assets/jdk-21.0.8%2B9) 与 [Zulu 元数据](https://api.azul.com/metadata/v1/zulu/packages/8f4adcb4-65aa-4568-8511-3aea77665b32)核对文件。SDKMAN 另用隔离目录，见 [SDKMAN 实测](../sdkman-actions.md) |
| Bun、Deno | 1.3.14 和 2.9.9 归档离线安装、重开、探测和删除。在线 1.5.0、2.9.10 各在 16384 字节后取消 | 另用实际二进制副本切换项目。取消不发布残缺目录，损坏的候选归档不冒充可用缓存 |
| .NET | 10.0.405 缓存重装、实窗中离页和重连、损坏缓存出错后重试，项目仍在运行时禁止卸载 | 9 和 10 的命令另跑实际 SDK。取消后原有有效归档摘要不变 |
| Zig | 0.17.1 和 0.18.0-dev.2034+ae71867f6 实际接收 54001240、54884284 字节，第二次各为 0。一次在 16129 字节后取消，另一次在解包时取消并保留完整缓存 | 上游开发版动态变化。项目命令测试执行绑定的 Zig 版本并保持前台进程 |
| Rust | 1.100.1 收到 141285572 字节，arm64 宿主上按原版来源实际执行 `x86_64-apple-darwin` 的 rustc | 另用合成归档验证缺少 install.sh 时的完整布局。缺失或无效程序、脚本链接、目录与非零退出均不发布。项目命令测试执行 rustc 的版本查询 |
| Ruby、Perl、Erlang | 系统与 MacPorts 扫描核对实际可执行文件。三组窗口分别测 Homebrew 装卸和取消、MacPorts 清理失败后重试 | 写入由[隔离包管理器](../../../../../tests/fixtures/language-runtime/package-manager.py)执行，检查真实 PTY、参数、结果刷新、退出码和宿主文件未动。没有使用管理员权限改系统软件包 |
| Flutter | 3.41.9 Stable 包的安装与删除，3.50.4 官方 SDK 的频道、诊断、项目、Android 页及正常与部分修复。两次实际剪贴板读回均与只读原文 2107 字符完全一致 | 首轮冷启动等待不足，调整实窗等待后整轮复测。只对比原文，不存用户诊断数据。16 项 General 操作与 9 组快捷操作用受控命令记录参数和失败状态。未连接真实 Android 设备 |
| RoadRunner、Swoole CLI | RR 2025.1.15 和 Swoole CLI 5.1.8 实际运行本地工程副本。3000 的静态 `/health.json`、3001 的 worker `/health` 与 `/json`、3000 的 Swoole `/health` 返回 200，依次停服释放端口 | worker 使用已有 CLI 8.3.32。单独的 RoadRunner MCP 默认实例检查 8080、授权、主机退出及停止。Swoole 配套资源的中断、无权限和失败合并用回环响应测试 |

三个运行样例是原版工作区的本地忽略文件，固定提交不携带这些文件。缺少样例时可先运行独立发行包和内置测试。样例源文件的 SHA-256 如下。

```text
roadrunner .rr.yaml be5ddb6dbaf3184197d603e5a121ef6d90accf4fb7f7fb715f79d6a83a988889
roadrunner public/health.json 7a84b664af8cba2bf599cc67071ebb9b9b17e7f75624975a6c0988f2b04a89cb
roadrunner-php .rr.yaml 5c6980b63203726c2b60c3beb08168d4a1ce21c301816a11ce89e19de9fbfb3e
roadrunner-php worker.php d0e3358aea72e32b7bd4382d73cf868cf2a6c26f178c74caf6a6ec6c86deb556
roadrunner-php composer.lock c78361bb754adef5b2394dd0cda6ce2a036f1e05abde043ccf1d7c145e9e4989
swoole-cli-native server.php 399b30cc0b519e2b505c67e1ca737838d1b7daafd7d8f579b759ee41e18a3d2c
```

### 缓存副本与文件属性

Bun、Deno、.NET 使用私有缓存副本附加 `com.apple.quarantine`。三组都经过真实安装、探测和移除。安装阶段断言缓存上的标记仍在，新发布文件没有继承扩展属性。未改用户提供的原始文件。`FLYENV_BUN_ZIP` 与 `FLYENV_DENO_ZIP` 分别指定 1.3.14 和 2.9.9 的归档，`DOTNET_ARCHIVE` 指向 10.0.405 的 arm64 tar.gz。包的输入摘要见[测试归档](archives.sha256)。

```sh
cargo test --locked -p flyenv-js-runtime --test static_packages cached_install_reopen_discover_and_confirm_removal -- --ignored --nocapture
python3 -B tests/ui/verify-dotnet-static.py --verified-cache "$DOTNET_ARCHIVE" --screenshots-dir "$D/dotnet-cache"
```

## 工程复核

这些结果对应同一批实现。Rust 计数取各测试二进制最后一次结果，隔离子进程输出不重复累加。真实环境的 `--ignored` 子集与常规测试分开记录。对于共享库，常规测试会自动包含它们既有的其他覆盖。

| 范围 | 结果 |
| --- | --- |
| 12 个 crate 的 `--lib` | 488 通过，21 忽略 |
| application 的 25 个集成测试二进制 | 55 通过，13 忽略 |
| 应用层另选 Java 发行、Node 同时运行、项目创建和 Python 的 `--ignored` | 6 通过 |
| interpreters、js-runtime、gradle、node 的 `--tests` | 99 通过，15 忽略。包含上述部分库测试 |
| flyenv-native 与终端 | 扩展库 3 通过，PTY 4 通过。含相同会话键的 provider 隔离、TTY 大小、Ctrl-C、子进程清理 |
| 版本缓存 | 16 个模块和 Maven 分别跨进程重开，各有两个样本。首次探测累计次数 [1, 1]，重开后 [1, 1]，只替换其一后 [2, 1] |
| 协议、架构 | 102 个 DTO 与枚举、652 个方法一致。运行时注册、重名、漏项、非法依赖和越界导入反例通过 |
| 质量检查 | Rust 库 Clippy `-D warnings`、NSH、TypeScript 和 18 个前端回归脚本通过。ohmyrust doctor 无阻断，部分可选工具缺失。deps 成功，audit 退出 2。起点 1105 文件与本轮 1128 文件均报 87 错误、270 警告，按文件与规则计数无新增 |

使用 `bash` 在仓库根执行以下检查。真实 SDK、联网和外部命令的用例需按各自源码中 `#[ignore]` 的注释提供条件。

```bash
export CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=1 CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
packages=()
for name in application core interpreters js-runtime java maven python golang node platform shared gradle
do
    packages+=(-p "flyenv-$name")
done
cargo clippy --locked --no-deps "${packages[@]}" -p flyenv-native --lib -- -D warnings
cargo test --locked "${packages[@]}" --lib --no-fail-fast
cases=()
for name in flutter_commands golang interpreter_projects java jvm_distributions language_create maven node_{installations,npmrc,projects,running,tools,updates,versions} python runtime_port_sources sdkman project_{actions,shell,terminal} installed_lists command_{identity,env} discovery_environment package_catalog
do
    cases+=(--test "$name")
done
cargo test --locked -p flyenv-application "${cases[@]}" --no-fail-fast
cargo test --locked -p flyenv-application --test runtime_cache -- --nocapture
cargo test --locked -p flyenv-interpreters -p flyenv-js-runtime -p flyenv-gradle -p flyenv-node --tests --no-fail-fast
cargo test --locked -p flyenv-native --lib
cargo test --locked -p flyenv-terminal --test pty -- --test-threads=1
for name in command-environment flutter-{general,android,project} language-templates node-{npmrc,project-documents,project-runs,versions} project-{editor,license,ports} runtime-{archive,preferences} startup-groups scheduling homebrew-updates rustup-rows
do
    node --experimental-transform-types "tests/architecture/$name.mjs" || break
done
nsh check
tsc --noEmit --pretty false
python3 -B scripts/check-wire.py --write --self-test
python3 -B scripts/check-architecture.py
python3 -B scripts/check-architecture.py --runtime --self-test
ohmyrust doctor --json
ohmyrust deps --cwd "$PWD" --json
ohmyrust audit --cwd "$PWD" --json
```

实测 TypeScript 使用 NSH 缓存内的 7.0.2。另对上列 12 个 crate 及 flyenv-native 用 `cargo clippy --locked --no-deps --keep-going` 加 `--lib --tests --message-format=short -- -D warnings`，退出 101。两条分别来自 `crates/application/src/settings/sources/macports.rs:459` 的循环内编译正则与 `crates/application/tests/wire/ai_cli.rs:255` 的冗余借用。二者与任务起点的内容逐字节一致。单独检查所有 interpreters 测试、static_packages、flutter_commands、runtime_cache 及上列库目标均通过。

静态发行包的真实安装测试需要单独执行。

- Rust 使用 `cargo test --locked -p flyenv-interpreters --test rust_release -- --ignored --nocapture`。
- Java 和 Maven 使用 `cargo test --locked -p flyenv-application --test jvm_distributions -- --ignored --nocapture`。`FLYENV_JVM_FIXTURES` 指向包含 `static-openjdk-21.0.13.1.tar.gz` 和 `maven-3.9.16.tar.gz` 的目录。`FLYENV_JAVA_VENDORS` 指向包含 `static-Temurin-21.0.8.tar.gz` 和 `static-Zulu-21.0.8.tar.gz` 的目录。

## 独立审查与门禁

[独立前审](../../../reviews/language-runtime-parity-pre.md)先固定范围和工作区起点。后审按 65 项共享、95 项专属、39 项运行时分别核对。每条行为在迁移 JSON 中给出独立材料、正反向断言与复核人。表内的 116 个条件排除原因保存在各自目标的报告中。门禁对 RR6 增加精确的嵌入输入对应关系，`roadrunner.yaml` 只有同时指向 `include_str!` 消费方 `roadrunner_service.rs` 时才可作为实现证据。只登记模板、错文件名、其他行为引用均由负例拒绝。

```sh
for m in bun deno dotnet erlang flutter golang gradle java node perl python roadrunner ruby rust swoole-cli zig
do
    python3 -B scripts/check-migration.py --plan "module.$m" > "$D/module.$m.plan.json" || break
    python3 -B scripts/check-migration.py --target "module.$m" --self-test || break
done
python3 -B scripts/check-migration.py
```

逐目标复核与全库状态分别判定。全库执行在开始时和改动后均停于 `module.apache/apache.foreground-service` 的独立后审过期。原有 Apache 行为及签章保持原样。V1 本轮范围限 macOS，未做 Windows、Linux 整机验收，也未重做 PHP 或 PHP-FPM 的模块验收。
