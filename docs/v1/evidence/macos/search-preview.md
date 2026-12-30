# 搜索引擎原地替换和工具栏回归

2026-12-31，macOS arm64。对照 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，FlyEnv-Rust 起点为 `5ec12a2dc5c313ba37e784bd0a81e39db5c18389`。

## 桌面实测

[默认路径和已有插件](plugin-desktop.md)、[系统授权与并发读取](plugin-desktop-late.md)、[配置、日志和浏览器面板](file-tools-and-panels.md)、[启动和失败提示](search-startup.md)各自记录复现、成功和保护反例。

在 1500×800 的桌面开发窗口核对安装行。Elasticsearch 9.4.4、Meilisearch 1.51.0、Typesense 30.2 和 29.1、ZincSearch 0.4.10 和 0.4.5 都来自原目录。Meilisearch 显示已有的 `server/meilisearch/1.51`。Elasticsearch 的三个配置文件和日志页均只有一组搜索、刷新键，左缘为 1354 和 1405，尺寸均为 52×32。此时浮钮关闭。安装程序、抽查的配置和数据目录、插件登记和安装身份元数据、系统 hosts 均无变化。正常使用期间用户偏好和桌面状态文件有更新。

原插件在先前获准的窗口中识别到 Homebrew OpenSearch 3.9.0。重新签名可能再次触发系统询问，未通过脚本操作授权框。Typesense 旧索引只做只读核实，真实写入和服务测试只使用隔离实例。用户数据及其截图不进入仓库。

## 本地归档

按 [README](../../../../README.md) 在独立构建目录执行 `nsh package --target macos` 和 `python3 scripts/archive-macos.py`。归档输入与最终工作树中的 2599 个构建相关文件核对一致。解压后的 `Contents/Resources/nsh/bundle.nshc` 与本仓最终 `nsh build --release` 的结果逐字节相同。ZIP 完整性检查和解压后应用、Helper、插件进程的签名校验通过。这是 macOS arm64 本地临时签名包，没有 Developer ID 公证，未替换用户安装。

```sh
OUT="$(mktemp -d)"
unzip -tq "$ZIP"
ditto -x -k "$ZIP" "$OUT"
APP="$OUT/FlyEnv Native PoC.app"
codesign --verify --deep --strict "$APP"
python3 -B tests/ui/verify-existing-search.py --app "$APP"
python3 -B tests/ui/verify-existing-search.py --screenshots-dir "$(mktemp -d)"
```

以待测压缩包的绝对路径设置 `ZIP`。两轮归档测试各启动四次，每次只开启一个内置模块，使用独立的旧版目录夹具。正式可执行程序没有接收数据根、偏好根及插件进程路径覆盖。核对它首次创建的版本缓存，六个可执行文件的原路径和版本均一致。插件登记、合成安装身份、安装文件以及备用根的内容和文件编号均未改变。

另做三轮诊断，将 OpenSearch 设为唯一显示的服务模块。第一轮只观察到 tools 初始化，未生成探测缓存。其余两轮均读到夹具的 2.19.0。插件异步注册与首页选择没有固定顺序，无法仅凭缓存确定第一轮的活动页或插件是否已注册。归档自动检查仅断言四个内置模块。开发宿主测试主动进入五个模块，两次均核对七行和历史选中项，另两次覆盖身份不可读、登记缺失。锁屏时系统辅助功能没有返回归档应用的窗口控件，未完成归档应用的按钮点击验收。真实 3.9.0 与合成夹具分开记录。

独立补审由 search_post 完成，结论通过。复核范围包括隔离策略、归档版本缓存、开发宿主安装行和选中项、身份与登记失败保护、夹具截图。归档按钮交互不在通过范围内。

## 工程复核

- `cargo test --locked --offline -p flyenv-application --lib -- --test-threads=3` 通过 204 项，16 项默认跳过。OpenSearch 与 Typesense 两个 crate 共 46 项通过，默认跳过的本机索引检查单独通过。另跑 4 项 Typesense 受管生命周期检查、实际引擎和面板流程，条件见[启动复测](search-startup.md)。
- `cargo clippy --offline --locked -p flyenv-opensearch -p flyenv-typesense --no-deps --all-targets -- -D warnings` 通过。应用库和 typesense_service 集成测试的 Clippy 命令通过，仍有旧警告。修改的 Rust 源文件格式通过。全库 `cargo fmt --all --check` 仍报告未改动的四处文件，分别为插件 schema.rs、caddy_service.rs、ai-cli 的 lib.rs 和 PHP extension_catalog 的 approval.rs。
- `nsh check` 和 `nsh build --release` 通过。构建报告既有的 @font-face 跳过提示。架构检查含 `--runtime`、`--self-test` 均通过。协议自检匹配 104 个类型和 666 个方法。
- `ohmyrust doctor` 和 `ohmyrust deps` 命令通过。`ohmyrust audit --cwd "$PWD" --json` 与起点按文件、规则、级别及消息对照，原有 87 个错误和 229 个警告仍在。另有 42 个警告仅在 .nsh 自动生成文件。未修改生成源码。
- 五个搜索目标和 16 个语言目标逐一运行 `python3 -B scripts/check-migration.py --target <ID> --self-test`。各目标验收通过，各自 56 条门禁自检通过。20 个共用文件工具的目标补跑 60 组共 180 个公共用例。Nginx 另复测常用配置、默认文件和错误日志。
- `python3 -B tests/ui/verify-plugin-market.py` 在英语浅色 1200×800、中文深色 900×800 各读取本地模拟插件源 13 次，均未请求下载插件包。
- `python3 -B tests/ui/verify-search-navigation.py --screenshots-dir "$(mktemp -d)"` 在中英文均通过。检查分类排序、开关、模块间标签状态、折叠、插件禁用和隐藏空分类。
- 全库 `python3 -B scripts/check-migration.py` 的首个失败与起点相同，为 `module.apache/apache.foreground-service`。按现有验证器逐条核对全部 374 条带双向记录的已验行为，受影响的 235 条独立后审均通过。原有 130 条失败的 ID 集合无增减，其中 129 条缺少有效后审，另有 `postgresql.service-profiles` 的已有行为归类问题。保留既有记录，未对无关项重新签字。
