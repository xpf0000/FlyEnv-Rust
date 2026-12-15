# RoadRunner macOS 验证

macOS 15.0.1 arm64。固定原版 c39c72d，[Vue 分支和真实模板](original/roadrunner/README.md)、[26 张基准图](original/roadrunner/VISUAL.md)、[独立审查](../../reviews/roadrunner-post.md)。

## 安装及配置

`FLYENV_ROADRUNNER_ARCHIVE="$ARCHIVE" cargo test --offline --locked -p flyenv-interpreters --lib roadrunner -- --include-ignored --nocapture` 通过 8 项。ARCHIVE 为校验过的官方 roadrunner-2025.1.15-darwin-arm64.tar.gz。实测版本后备命令、成功缓存、失败重试、旧字段重复加载、五种候选中的优先选择、配置快编、模板、拒绝链接、官方缓存安装和卸载。随后增加旧 Custom 和 Octane 仅同步端口用例，`cargo test --offline --locked -p flyenv-interpreters --lib roadrunner_project` 通过 5 项。

`cargo test --offline --locked -p flyenv-interpreters --lib roadrunner_release::tests::official_install_and_uninstall -- --ignored --nocapture` 不传缓存，在新临时目录中走官方网络。OneEnv arm64 返回 29 项。两次均等待 Installed，检查运行时的真实版本、受管目录发现、收据确认卸载及目录删除。无警告，摘要均为 cc0521bd31478cc39403c2f090fc73db45e87e33a66b6783e9bcf096f321729a。

| 2025.1.15 | 网络归档字节 | 测试耗时 |
| --- | ---: | ---: |
| 官方缓存包 | 0 | 11.13 秒 |
| 首次下载 | 19168733 | 143.51 秒 |

## 工程检查

- `python3 scripts/check-wire.py --write --self-test` 通过 63 个类型和 289 个方法，包括 inspectProject 和 createConfig。架构 --runtime 和 --self-test 通过。tsc、nsh check 和解释器 clippy 通过。
- `cargo test --offline --locked -p flyenv-core --lib files::tests` 匹配 5 项，均通过。包括项目内容未变时仍准备配置、准备失败和准备期间的外部改写。该过滤同时匹配两项 profiles 测试。

## 正常 AppKit 入口

执行 `python3 -B tests/ui/verify-roadrunner.py --binary BINARY --screenshots-dir OUTPUT` 及带 `--archive ARCHIVE` 的扩展流程，各退出 0。BINARY 为从上述包中解出的 rr。两次均为新的私有用户根，目录夹具有三个版本，安装目录使用外部路径与真实可执行文件。未代替实际站点或系统服务。

- 1200×800 英文浅色 [编辑器](roadrunner/en-add.png)、[Worker](roadrunner/en-worker.png)、[Octane](roadrunner/en-octane.png)、[Existing](roadrunner/en-existing.png)、[Custom](roadrunner/en-custom.png)、[Fileserver](roadrunner/en-fileserver.png)。加号即时写入 .rr.yaml，保存后记录绑定 rr、主配置和相对命令，未保存临时 revision。
- [真实运行](roadrunner/en-running.png)时 GET /index.html 返回 200 及指定正文。编辑端口后旧监听关闭、新端口正文正确，停止后再次确认端口释放。外部改写触发[冲突](roadrunner/en-revision-conflict.png)，确认重读后再保存仍保留外部注释。删除 .rr.yaml 后不改项目保存可重建文件。
- [Static 安装](roadrunner/en-installed.png)、[受管行](roadrunner/en-managed.png)及[卸载确认](roadrunner/en-removal.png)使用官方缓存。取消保留文件，明确确认后只删除受管目录，外部同版本保留。
- 900×800 中文深色重开，[启动](roadrunner/zh-CN-running.png)和停止均验证真实端口及正文，[编辑](roadrunner/zh-CN-edit.png)和[下半屏](roadrunner/zh-CN-lower.png)可取消。
- RoadRunnerPresets.test.tsx 和 SwoolePresets.test.tsx 的 macOS NSH 测试各 2 项通过，覆盖快改保留参数、同一次换目录和手选预设、PHP 路径转义与共享行为。未实测 PHP Worker、Octane 框架、外部配置授权与独立 MCP 服务。
