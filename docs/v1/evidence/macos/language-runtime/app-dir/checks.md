# 安装扫描、探测失败与全局 npmrc

2026-12-29 至 30 日，macOS 15.0.1 arm64。基线、起点与适用范围见[增量前审](../../../../reviews/language-runtime/app-dir-pre.md)。[本轮初始更改](changes.tsv)记录收到截图后的第一阶段，后续原目录和首次启动改动见[分阶段摘要](../../desktop-storage/changes.tsv)。

## 同状态窗口

截图均来自临时目录。原版运行固定提交的 Vue 组件并回放对应输入，Native 通过 App.tsx 实际扫描临时二进制并读写临时用户文件。原版工装只装载目标组件。比较主表、编辑器、状态与交互，不将工装的侧栏数量当作用户偏好。两端临时路径、提示换行、原生窗口边框、菜单字重、行高及编辑器底栏按钮布局仍有差异。

| 场景 | 原版 | Native | 实际观察 |
| --- | --- | --- | --- |
| Bun，未加入 PATH | [Vue](original-bun-service.png) | [原生](native-bun-service.png) | 三行 1.3.14、1.2.23、1.1.45，顺序相同，无需手动添加目录。 |
| Bun，旧版已设置环境变量 | [Vue](original-bun-env.png) | [修改前](before-bun-env.png) · [修改后](native-bun-env.png) | 1.3.14 同时命中旧链接和 PATH，显示蓝勾。1.1.45 仅在 PATH 内，显示橙勾。1.2.23 的选中状态与备注独立恢复。 |
| Node 失败 | [Vue](original-node-failed.png) | [修改前](before-node-failed.png) · [修改后](native-node-failed.png) | 可用行保留。失败行显示命令、测试动态库路径和状态 134，不能用于别名或项目。 |
| 修复同一文件后刷新 | 同一版本探测契约 | [恢复](native-node-restored.png) | 受控测试程序修复后，刷新显示 22.23.3。下方真实 Homebrew 安装仍缺库，继续显示独立的红色错误行。 |
| 用户 npmrc | [Vue](original-en-node-npmrc.png) | [原生英文](native-en-node-npmrc.png) · [中文旧目录](native-node-npmrc.png) | 默认打开 HOME 下的 .npmrc。读取、编辑、保存和重新加载不依赖当前 Node 版本。缺失、空文件、软链接和并发改动单独验证。 |

可复测命令如下。截图目录由调用者指定，临时 profile 由测试创建并清理。

```sh
python3 -B tests/parity/original-renderer/language-runtime-probe.py --app-dir --screenshots-dir "$out/original"
python3 -B tests/parity/original-renderer/node-npmrc-probe.py --screenshots-dir "$out/original-config"
python3 -B tests/ui/verify-runtime-appdir.py --screenshots-dir "$out/native"
python3 -B tests/ui/verify-node-npmrc.py --screenshots-dir "$out/npmrc"
python3 -B tests/ui/verify-runtime-appdir.py --desktop-storage --locked-storage --screenshots-dir "$out/upgrade"
python3 -B tests/ui/verify-runtime-bindings.py --desktop-path
node --experimental-transform-types --test tests/architecture/runtime-environment.mjs
```

## 向前与反向检查

- 旧版 AppDir 从 RunPath 派生。分别构造旧名、新名、显式数据根和隔离 profile。旧名布局按所有语言提供者和 Java 下的 Maven 各自的目录结构扫描两套可执行文件。其余三种布局检查 Node、Bun、Flutter 和 Rust。包括 Flutter 静态包、Rust 多层目录、SDKMAN、Java 包目录及 Node 既有安装格式。验证非选中根不被合并，重复 PATH 别名去重，未手填目录也能读全。安装来源与删除权限分离。
- 按 Tool/path.ts 和 ServiceManager/EXT/store.ts 的实际匹配逻辑核对环境标记。读取 R/env 直接子目录的真实路径，Python 同时识别 python 和 python3 的可执行链接。各语言展示安装目录、命令与父目录、bin 或 sbin 的匹配结果。原生受管绑定优先。解绑后仍能见到保留的旧链接。Maven 行的版本与路径高亮只看 PATH。旧版标记不会自动授予删除、写入 shell 配置或替换链接的权限。
- 旧版跨进程调用按具体工具提取版本。构造输出无行尾警告、有效版本在 stderr、两个流含不同版本、非零退出、失败后更换二进制、过时的版本缓存。检查标准输出优先级、错误行、缓存失效和项目执行前的身份重验。Node 失败只显示其实际出错信息，不能从目录名生成可用版本。
- 临时 HOME 和不同的 userData 分别放入不同配置。读取真实用户路径的逻辑在测试内用替身验证。显式指定调试 profile 未获授权时不得触碰主用户文件。旧版项目和版本备注的首次转换、原生选择器重读及启动后修改的持久性见[桌面存储验证](../../desktop-storage/checks.md)。

## 命令、备注和界面回归

同一版本的安装行可以同时命中 PATH 和旧版链接。复测前，1.3.14 与 1.1.45 都显示橙勾。接入旧链接后，1.3.14 命中两处，显示蓝勾。固定提交的 Vue 表格和新版窗口均显示 1.2.23 的“旧版备注”。原版工装为表格提供版本与备注，环境判断从固定提交读取。新版从 Electron 实际写出的数据恢复备注和选中项。

[17 个入口的两次启动](bindings.tsv)记录实际窗口的测试结果，包含 Java 内嵌的 Maven。每个入口先提供指向 2.9.1 的旧链接，在 2.10.0 添加备注、绑定命令并设置别名。重启后核对持久化文件和标记，在隔离的 Bash 和 Zsh 中先比对命令路径，再实际执行。解绑后 2.9.1 的蓝勾恢复，原链接的文件号和目标不变。Python 另外覆盖只有 python3 的情况。仅传 `--desktop-path` 时一次运行全部 17 个入口，复测单个入口可追加 `--module bun`。测试全程只写临时 HOME。

[补旧环境标记前的 98 个同状态窗口](window-checks.tsv)按模块及文件名与各模块验收目录对应。对照原 Vue、上轮 Native 和本次首轮 Native 图片，逐帧核对尺寸，记录原 Vue 和本次首轮 Native 的 SHA-256 及归一化平均绝对误差。旧环境链接另按上表的 Bun 蓝勾、橙勾和 17 个入口的两次启动单独核对。原版对照只注入两套测试版本，Native 同时发现了系统安装，例如 Deno 2.9.9 和 Erlang 16.4.0.6、15.2.5。对照时按程序路径定位测试行，尺寸相等不代表行数或内容相同。数值用于回看位置和内容差异，行为以实际操作断言为准。覆盖 1200 英文浅色、800 中文深色、1480 中文浅色。另核对 148 份公共探针，其中 31 份因测试入口改动重跑。首次复拍有 4 份缺返回状态图，另有 Java 配置分支需要显式包含，分开复测通过。重新计算后没有缺失或过期项。

```sh
for module in bun deno dotnet erlang flutter golang gradle java node perl python roadrunner ruby rust swoole-cli zig
do
  python3 -B tests/ui/verify-language-runtime.py --module "$module" --full --screenshots-dir "$out/full" || exit 1
done
for test in InstalledAlias InstalledRows ServiceTable
do
  nsh test "tests/ui/$test.test.tsx" --target macos || exit 1
done
cargo test --locked --offline -p flyenv-application --test command_env --test command_identity --test installed_lists
```

三个 NSH 组件套件共 14 项，三个应用集成套件共 6 项通过。架构测试中环境标记、消息翻译与启动组共 39 项通过。

## 已执行

以下 macOS Rust 检查全部通过。七个语言实现库 88 项，平台扫描 3 项，Rust 发现集成测试 3 项，应用层 18 个集成测试文件 39 项（不重复计入其中派生的子进程）。其中包含为四个目录布局分进程运行的测试。另用本机两套 Python 与两套 Node 跑显式的真实可执行文件测试，共 3 项。依赖在线下载、外部系统配置或平台安装器的忽略项不计入通过数。

```sh
cargo test --locked --offline --lib --no-fail-fast -p flyenv-java -p flyenv-golang -p flyenv-gradle -p flyenv-maven -p flyenv-node -p flyenv-interpreters -p flyenv-python
cargo test --locked --offline -p flyenv-platform --lib scan::
cargo test --locked --offline -p flyenv-interpreters --test rust_discovery --test discovery
cargo test --locked --offline -p flyenv-application --no-fail-fast --test runtime_cache --test node_installations --test node_npmrc --test node_versions --test node_updates --test node_projects --test node_tools --test interpreter_projects --test project_actions --test jvm_distributions --test java --test golang --test maven --test flutter_commands --test flyenv_versions --test restart_probes --test runtime_port_sources --test python
cargo test --locked --offline -p flyenv-application --test python -- --ignored --test-threads=1
cargo test --locked --offline -p flyenv-application --test node_running -- --ignored --nocapture
```

实际窗口还运行了 verify-node-installed、verify-maven-installed、verify-java-projects、verify-go-projects、verify-runtime-pickers 和 verify-node-npmrc。使用本机 Node 24.14.0 与 22.14.0、Go 1.24.5 与 1.26.5、JDK 21 与 25、Maven 3.9.13 与 4.0.0-rc-5，并隔离项目目录和测试配置。

本机只读观察中，旧 RunPath 下三套 Bun 均能显示。Node 24.14.0、22.21.0、25.8.1、MacPorts、fnm 可分别识别。Homebrew node@22 的 22.23.3_1 指向缺失的 libsimdjson.34.dylib，实际命令失败。应用显示这个原因，未改 Homebrew、全局依赖、用户 PATH 或真实 npmrc。没有将真实配置、主机截图或应用凭据放入验收目录。
