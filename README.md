# FlyEnv Native PoC

FlyEnv 基础界面与 Nginx 模块的原生迁移验证。桌面 UI 使用 Native Shell TSX，系统操作位于 Rust。当前参考环境为 Apple M1、macOS 15.0.1、FlyEnv 4.21.2。技术选型见 [最终报告](docs/FINAL-REPORT.md)，验收记录见 [综合验证](docs/GATE-6.md)。

模块开发从[接入手册](docs/architecture/ADDING-A-MODULE.md)和[开发验证表](docs/DEVELOPMENT.md)进入。当前业务边界和各阶段实证见[架构索引](docs/architecture/README.md)，首次技术选型的报告归档在[历史文档索引](docs/README.md)。

本机发行包可直接解压后打开；新检出请使用下方打包命令生成。[macOS arm64 ZIP](dist/FlyEnv-Native-PoC-macOS-arm64.zip) · [本轮帮助程序归档与校验值](docs/v1/evidence/macos/helper-package.md) · [早期发行记录](docs/evidence/macos-release.txt)

## 开发与启动

安装 Xcode Command Line Tools、rustup 和 Native Shell 0.8.1。当前工具链实测 Rust 1.100.1，NSH 的 Rust crate 要求 Rust 1.97 或更高。AppKit 要求 macOS 14 或更高。运行打包好的应用无需 Cargo、Node.js 或 Electron。Homebrew 功能需要本机已有 brew。

```sh
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
export RUSTC="$HOME/.cargo/bin/rustc"
rustup toolchain install 1.100.1 --profile minimal --component clippy --component rustfmt --no-self-update
rustc --version
curl -fsSLo /tmp/nsh-install.sh https://nsh.dev/install.sh
NSH_VERSION=v0.8.1 sh /tmp/nsh-install.sh
nsh check
cargo build --locked -p flyenv-plugin-worker
FLYENV_PLUGIN_WORKER_BIN="${CARGO_TARGET_DIR:-$PWD/target}/debug/flyenv-plugin-worker" nsh run --target macos
```

调试时用 `FLYENV_PLUGIN_WORKER_BIN` 指向本地构建的插件进程，路径必须为绝对路径。修改进程代码后重新运行上面的 Cargo 构建命令。该变量仅在启用 Rust 调试断言时生效。发行应用从包内的 `Contents/Helpers/flyenv-plugin-worker` 启动专属进程。

目录内的 rust-toolchain.toml 固定使用 Rust 1.100.1，以匹配已验证的锁文件依赖和 Native Shell Rust crate 要求。PATH 中若有 MacPorts 等来源的 rustc，应把 rustup 放在前面。生成的 .nsh/ 包含类型声明与 runner workspace。仓库同时提交业务 Cargo.lock 与 .nsh/rust/Cargo.lock，以复用验证过的依赖版本。可在资源有限的机器上设置 CARGO_BUILD_JOBS=2，或用绝对路径 CARGO_TARGET_DIR 在同一 checkout 的构建之间复用缓存。无需配置全局 RUSTC_WRAPPER。

```sh
nsh package --target macos -o dist
python3 scripts/archive-macos.py
```

需要更小的 macOS 包时，在仓库根运行 `sh scripts/package-macos-compact.sh`。默认输出到 `dist/compact/`，也可传入独立输出目录。脚本对主程序和插件进程使用体积优先优化、全程序链接优化和符号剥离，保留 Rust 异常展开。Go 帮助程序省去调试信息。签名前请用 `otool -L` 核对各可执行文件的系统依赖。脚本只做本地 ad hoc 签名，不提交公证。

如需压缩已附票的 arm64 应用，可在包含应用、许可和迁移工具的分发目录运行下面的命令。打包端使用支持 `--arm64` 的 xz，解压端可直接用 macOS 自带的 tar。归档后应在新目录解压并复核签名、票据及文件内容。

```sh
set -o pipefail
COPYFILE_DISABLE=1 /usr/bin/tar -cf - --no-mac-metadata --no-xattrs --no-acls \
  "FlyEnv Native PoC.app" Licenses "Migration Tools" \
  | xz -T1 -c --arm64 --lzma2=preset=7e,dict=16MiB > ../FlyEnv-macOS-arm64.tar.xz
```

macOS 归档还需要 Go 1.24.5 或兼容版本及 macOS SDK。脚本默认从本仓库的 [helper-go](helper-go/README.md) 编译本机架构的常驻帮助程序，也可用 `--site-helper` 指定已签名的构建。这两种方式都会生成 ad hoc 签名的本地应用。归档同时使用 macOS 自带的 `osacompile` 构建[授权提示小程序](docs/v1/modules/helper-macos-prompt.md)。正式安装要求应用、提示小程序和帮助程序均有原团队的 Developer ID 签名。仅替换帮助程序不能满足该条件。

使用 `dist/FlyEnv-Native-PoC-macOS-arm64.zip` 解包后的应用进行本机发行验收。NSH 生成的 `dist/FlyEnv Native PoC.app` 是归档输入。归档脚本验证其 ad hoc 签名，按锁文件构建 FlyEnv 自有的 Release 插件进程，在临时副本内先签名进程再签名应用，验证两者后生成 ZIP。原输入保持不变。归档内的 `Licenses` 收录 FlyEnv 许可证、Rust 依赖清单、独立的插件进程依赖清单和可用的许可证文本。源码图标和原版素材的授权见 [FlyEnv BSD 许可证](docs/LICENSE-FlyEnv.txt)。本地发行与 Apple Developer ID 签名、公证及商店发布是独立步骤。

### Linux 和 Windows 帮助程序归档

使用 Go 编译与桌面程序同一架构的帮助程序。原生 runner 先由 NSH 生成，以下脚本读取原始归档并生成独立副本。路径按实际输出替换。

```sh
nsh package --target linux
python3 scripts/archive-linux.py "$LINUX_TAR_GZ" --target aarch64-unknown-linux-gnu
nsh package --target windows --name FlyEnv
python3 scripts/archive-windows.py "$WINDOWS_ZIP" --target x86_64-pc-windows-msvc
```

设置中的帮助程序行负责手动修复。需要权限的 Windows 操作可选择帮助程序或 UAC。使用独立配置调试时不会接管默认目录的系统权限。已验证范围与限制见 [帮助程序工作包](docs/v1/modules/helper.md)。

## 使用

启动后进入 Nginx 服务标签。扫描结果列出从磁盘找到的二进制。版本页从 FlyEnv 数据源获取安装包。配置页读取当前数据目录的 nginx.conf，可编辑、保存、运行配置检查。服务页可选择二进制并启动、停止和重启。macOS 空数据根默认不监听端口。配置站点或在 http 块中添加 server 后，监听地址由该配置决定。日志页按增量读取 error.log 和 access.log。

在 macOS 站点页保存后，FlyEnv 会自动将站点接入可识别的原版 Nginx 默认配置。原有站点在新版启动或检查 Nginx 时也会载入。**默认 HTTP 80 和启用 SSL 后的 HTTPS 443 监听所有 IPv4 接口，局域网设备可能访问。** 如需仅限本机，使用回环高端口，例如 HTTP 8080 和 HTTPS 8443。手工配置的监听地址以配置文件为准。详见[站点配置与升级](docs/v1/modules/host-sites.md)。

Homebrew 的版本检测运行 brew --version。版本库还会读取配方、已安装版本及更新状态，预览更新时检查依赖与受管服务。安装、卸载、更新和清理旧版本会修改 Homebrew 环境，确认后在内嵌 PTY 中运行。终端面板可返回现有会话，结束按钮关闭所属会话。尚未迁移的模块通过导航入口显示迁移状态。

正式侧栏中的 Redis 按所选主版本管理配置、服务日志和数据库。Redis 的第二模块验证另有独立 AppKit 入口，设置 `FLYENV_ARCH_REDIS=1` 后使用临时配置和回环端口验证它与 Nginx 同时运行。范围与运行结果见[第二模块验收](docs/architecture/SECOND-MODULE-VALIDATION.md)。

## 数据与隔离

正常启动会复用旧版正式目录。替换应用前请先退出旧版，让它释放 IndexedDB 和 localStorage 的文件锁。首启会在窗口加载前自动转换旧版前端数据，无需运行导出脚本。原数据库保留，已转入的条目不会在下次启动时重复导入。具体范围见[旧数据与首启](docs/v1/modules/desktop-storage.md)。

- macOS 的用户配置和浏览器数据优先使用已存在的 `~/Library/Application Support/PhpWebStudy`，其余使用同级的 `FlyEnv`。继续读写原 `user.json`，只改相应字段。独立测试可指定绝对路径 `FLYENV_POC_HOME`，此时不接入正式用户配置和浏览器数据。
- Linux 使用 `$XDG_CONFIG_HOME/FlyEnv` 或 `~/.config/FlyEnv`。Windows 普通安装从 `%APPDATA%\PhpWebStudy` 或同级 `FlyEnv` 读取旧数据，原生受保护文件仍在 `%LOCALAPPDATA%\FlyEnv-Native-PoC`。便携版使用 `%PORTABLE_EXECUTABLE_DIR%\FlyEnv-Data`。
- macOS 正常启动沿用原版全局数据根。优先使用非空的 `FLYENV_DATA_ROOT`，否则已有 `~/Library/PhpWebStudy` 时选它，其余情况使用 `~/Library/FlyEnv`。公共安装扫描从该根下的 `app` 发现已下载版本。
- macOS 的正式入口从同一全局数据根读取 `plugins.json`、`plugins/`、`.plugin-install-secret` 和 `plugin-data/`。原版 OpenSearch 同时需要启用官方插件和找到实际引擎。系统可能要求当前用户授权 FlyEnv 读取自己的安装身份。若拒绝，原凭据保留；下次正常打开应用可重试。只有当前账户的标准用户配置根、未覆盖全局数据根且未指定便携目录时才调用系统校验。自选目录与临时用户不会借用日常账户的钥匙串。若全局目录没有插件记录、身份或已有包与数据，旧 Rust 用户配置里的独立安装继续原地使用。两套都存在时优先使用全局目录，不合并或搬移。
- 对照本机已有安装时，先确认预览与原版使用同一用户配置和数据根。NodeJS 的 `.npmrc` 页面直接打开 `~/.npmrc`，无需选择 Node 版本。显式设置 `FLYENV_POC_HOME` 会隔离个人配置。若两个变量都只为临时测试而设置，可用 `env -u FLYENV_POC_HOME -u FLYENV_DATA_ROOT FLYENV_PLUGIN_WORKER_BIN="${CARGO_TARGET_DIR:-$PWD/target}/debug/flyenv-plugin-worker" nsh run App.tsx --target macos` 打开日常环境。使用自定义原版数据根时保留对应的 `FLYENV_DATA_ROOT`。
- Nginx 使用该根下的 `server/nginx/common`。保存配置、恢复后保存及清空日志会直接影响原版文件。两端不要同时运行同一前缀。静态包安装到 `app/nginx-版本`，缓存位于 `server/cache`。旧版安装无需补写新版收据。版本页可定位安装目录，输入 Force Delete 确认后才删除。
- 显式设置 `FLYENV_POC_HOME` 时，Nginx 的配置、日志和安装写入继续使用隔离的 `nginx/common` 和 `nginx/packages`。隔离扫描时另设临时 `FLYENV_DATA_ROOT`。旧 PoC 的偏好、包和配置不会被搬移或覆盖。
- 使用其他监听地址或自定义配置时，按实际错误处理端口或文件权限。应用不会自动申请 root 权限。

正式首启会保留旧版 llama.cpp 设置和模型关联。插件自行复核当前目录与文件身份。另有独立备份时，仍可从已安装的官方 llama.cpp 插件设置页导入旧版模型、受管运行时和配置。macOS ZIP 附带的 `Migration Tools/llama.cpp` 提供副本导出工具和步骤。[旧版 llama.cpp 迁移说明](scripts/legacy-llama/README.md)

## 自动化验证

在项目根目录启动，原生 UI 测试需 WindowServer 会话。在线下载测试需能访问版本接口和包源。用新的绝对路径隔离所有交互式测试。

```sh
export FLYENV_POC_HOME="$(mktemp -d)"
python3 scripts/check-architecture.py
cargo fmt --all --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test -p flyenv-application --locked --test workflow -- --include-ignored --nocapture --test-threads=1
nsh check
nsh test tests/Gate0.test.tsx --target macos
nsh test crates/terminal/tests/terminal.test.tsx --target macos
python3 scripts/verify-workflow.py
```

原生 Editor 快捷键可单独运行 `nsh test tests/ui/EditorCommands.test.tsx --target macos`。脚本使用独立目录、临时回环端口和只读 Homebrew 版本查询。测试流程见 docs/evidence/workflow.steps。手动验证 Homebrew 安装/卸载时，请使用允许变更的测试账户。中文输入法、系统剪贴板和跨平台检查见各 Gate 报告。

## ohmyrust

```sh
cargo install --git https://github.com/agnogad/ohmyrust --locked
ohmyrust install --project "$PWD"
ohmyrust port --cwd ../FlyEnv --json
ohmyrust doctor --cwd "$PWD" --json
ohmyrust init --cwd "$PWD" --dry-run
ohmyrust audit --cwd "$PWD" --json
ohmyrust gate --cwd "$PWD" --strict --json
ohmyrust deps --cwd "$PWD" --json
```

工程使用官方 mixed 模板。项目技能位于 .agents/skills/。cargo-deny 和 cargo-machete 参与严格检查，可单独安装。原版对照、原生终端、编辑器差异及当前平台限制分别见 [功能映射](docs/FEATURE-MAPPING.md)、[终端验证](docs/TERMINAL-FEASIBILITY.md)、[配置与日志](docs/GATE-4.md) 和 [平台兼容性](docs/PLATFORM-COMPATIBILITY.md)。
