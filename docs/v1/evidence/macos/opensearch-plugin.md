# OpenSearch 0.1.1 · macOS arm64

2026-12-16。对照 [原版 c39c72d](original/opensearch-plugin/README.md)、[迁移清单](../../modules/opensearch-plugin.md)及[独立前审](../../reviews/opensearch-plugin-pre.md)。测试只用原有 Homebrew 包。用隔离测试身份从回环市场安装 SHA-256 为 55530ebe6967a2b15fab50d15d7cfb3fa7afde76f461212c345d6eee370dbc45 的原版插件。临时包装脚本复用已安装的引擎，配置、插件、数据和日志在测试目录内。子进程禁止向目录外写入，网络仅允许回环，测试 brew 只允许查询 cellar。没有修改系统信任或打开浏览器。

## 运行方法

仓库根按开发手册配置。真实用例要求预装 OpenSearch 和 OpenSearch Dashboards 3.9.0、OpenJDK 25 与 Node 22，测试不安装这些依赖。

```sh
export FLYENV_TEST_OPENSEARCH_ARCHIVE="$PWD/../FlyEnv/dist/plugins-release/opensearch-0.1.1.flyenv-plugin"
cargo test --offline --locked -p flyenv-application --lib approved_opensearch_package_and_host_lifecycle -- --ignored --nocapture
cargo test --offline --locked -p flyenv-opensearch --lib
node --test tests/architecture/opensearch.cjs
node ../FlyEnv/node_modules/typescript/bin/tsc --noEmit
python3 scripts/check-wire.py --write --self-test
```

## 首轮证据

- 隔离测试 13.77 秒通过。AppContext 拒绝未安装的模块，安装后发现 3.9.0，读取三份配置，验证旧 revision 拒绝和开发模式往返。Java PID 40185，HTTP 56543、传输 56544，Node started 与 HTTP 200 均成立。占用 5601 后面板改选 5602，Node PID 40259，重开同一地址复用 PID。单独停止后端口与标记消失，旧代次失效，主服务仍响应。随后停主服务并停用插件。
- 第一轮 18 项模块单测、11 项界面逻辑和 TypeScript 检查通过。协议负例拒绝预期漂移，64 个类型、530 个方法吻合。首次 NSH 检查期间新增撤销接口，编译中途使用旧模块失败，待重验。

## 独立审查后复测

- 真实隔离测试第二轮用时 20.11 秒。JVM 42960，HTTP 57046，传输 57047。面板 5602、Node 43347。同版后端增加 JVM 所持回环连接检查，单停与拒过期代次通过。重新 prepare 和 open 确认 /api/status，主服务停止同时回收新面板，端口与两个标记均消失。插件停用后 terminal.catalogOpen 返回 plugin_unavailable。
- 配置链接消失及改向、同名文件来源切换、轮转后旧游标清除、切换版本后旧保存、开发模式与 TLS 并发、重新签发后的键唯一性均已纳入。21 项模块测试通过，严格 Clippy 无警告。插件 62 通过，AI Memory 独立 worker 1 项按原标记忽略。终端 2 项通过。界面与插件替换 13 项通过。TypeScript、架构负例与运行时、nsh check 均退出 0。
- 适配差异包括以实际 YML 为准刷新开发模式，路径状态仅作内存缓存。面板按普通点号格式保留原文和注释，遇到嵌套映射或跨行替换无法保持解析一致时再序列化，可能移动或丢失注释。面板进程只接管当前监管实例，拒绝根据旧 PID 接管未知进程。真实安装缺失包、真实操作系统信任、外部集群、旧版用户目录及托盘点击未验。

```sh
cargo clippy --offline --locked -p flyenv-opensearch --all-targets -- -D warnings
cargo test --offline --locked -p flyenv-application --lib plugins::
cargo test --offline --locked -p flyenv-application --lib terminal::
node --test tests/architecture/{opensearch,plugin-replacement}.cjs
python3 scripts/check-architecture.py --self-test
python3 scripts/check-architecture.py --runtime
nsh check
```

## 原生窗口及收尾复测

首次英文窗口的禁用标签断言不适用，改查实际持久化的选中路径。随后 macOS 沙箱拒绝调用带 setuid 位的 /bin/ps，后端按预期拒绝签发。改为 libproc 枚举可执行文件路径，只为 JVM 核对 argv 的配置参数，权限错误继续拒绝签发。新增当前进程识别测试。第三轮真实生命周期 15.35 秒成功，JVM 47665，HTTP 58450、传输 58451，Node 47775 使用 5602。实窗首轮反馈缺失文件只给系统英文，已补 CA 缺失与不匹配的独立双语反馈。最终模块测试 23 通过、严格 Clippy、12 项控制器测试和类型检查通过。

```sh
shots="$(mktemp -d)"
python3 -B tests/ui/verify-opensearch-plugin.py --language en --screenshots-dir "$shots"
python3 -B tests/ui/verify-opensearch-plugin.py --language zh --screenshots-dir "$shots"
```

[32 个窗口状态](opensearch-plugin/sha256.txt)，英文浅色 1200×800 与中文深色 900×800 各 16 张，分别 14 次 NSH 交互。版本 2.19.0 为隔离夹具，非真实 OpenSearch 引擎。验证三文件、运行时禁用签发、拒绝 HTTPS 面板、开发模式重启取消与同意、缺失文件、无签发权限、密钥不匹配后保持原文件、成功重试的两个证书链与私钥权限及备份、源码自动刷新、日志和隐藏 brew。原生重启对话框按载荷及 PID 验证。版本页缺少安装与文档引导，公共组件另修。[视觉复核](../../reviews/opensearch-plugin-visual.md)。
