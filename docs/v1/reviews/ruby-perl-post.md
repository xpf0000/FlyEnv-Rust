# Ruby 和 Perl 的 macOS 业务后审

**APPROVED**。独立审查人 `/root/rp_backend_post`。固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，原生工作树起点 `878dd6ecdebe85b0be357291d01af1678fd32330`。比对[独立前审](ruby-perl-pre.md)、[业务清单](../modules/ruby-perl.md)、两个仓库的入口与历史，以及起点后的生产差异和新增文件。结论仅适用于 macOS arm64 的项目注册、受管项目、发现和隔离来源查询。R4 的消费者按各自范围保留。

## 初审 CHANGES_REQUESTED

**R1、R2 并发冷启动。** 原版 `LanguageProjects/ASide.vue` 同时启动主端口不同的服务项目。原生 `ProjectRuns.runGroup` 也并发发起，`routes.rs` 的启动准入为共享读锁，`LanguageProjects` 按 ID 分开上锁。重开后未进 Service 时，`InterpreterModule::verify`（初版对象 `c20f35e`）会为每个项目单独发起发现。两个独立项目和 Service 刷新共用一个 `ScanControl`，后来的查询使正在执行的验证过期。先打开 Service 再逐项启动的窗口测试覆盖不到这一输入。

收到问题后主线加入 `crates/application/tests/interpreter_projects.rs`。两个自定义目录绑定不同项目，重开并修改程序指纹，屏障释放两个启动请求，60 ms 后刷新列表。主线 `rp-cold-red.log` 失败，我在独立临时 HOME、TMPDIR、FLYENV_DATA_ROOT 下复跑 `interpreter_projects-71a7407bd7e9fcc9 --test-threads=1 --nocapture`，1.50 秒后同样失败，两个启动均报 `version scan superseded`。

**修订复验通过。** 核对 `interpreters/src/lib.rs`（`e14f98b`）和 `discovery.rs`（`ba7f4a6`）。同模块的冷验证与列表扫描共用一把锁，进入后再查已验证路径。等待期间每 20 ms 检查取消和请求期限，不占全局扫描槽位。不同语言独立，热验证直接查路径、指纹和版本。主线 `rp-cold.log` 中 `cargo test -p flyenv-application --test interpreter_projects` 通过。我在新的隔离目录复跑重新编译的同名测试，4.19 秒通过。两种语言均核对了并发启动状态、两个执行标记、刷新结果、停止请求和退出。此用例从 Rust 真实注册路由发起，使用脚本夹具，未点击侧栏。

## 逐项核对

- **R1 注册与项目。** 原版两组 Module.ts、Index.vue、aside.vue 与原生两个 Module.tsx、contract.json、Wire.ts、语言项目组件、TS 与 Rust composition、Cargo 依赖及两份锁文件一致。两个 macOS 模块各自持有项目、偏好、运行状态和探测目录。保留序号 19、托盘与组控声明，默认项目页。Service 表没有解释器启停项。配置和日志针对项目。Ruby 独有 RubyMine，后端按登记 ID 和修订校验目录、编辑器与 URL 编码。共用命令记录器覆盖打开失败，未打开真实 IDE。应用许可回归从 `unknown_module ruby` 变为八种语言通过，服务和普通项目共同计数，互不占用其他语言额度。
- **R2 发现。** 原版 `fork/module/{Ruby,Perl}/index.ts`、`util/Version.ts` 和已删除的 `043533fa:scripts/bin-version-cache-test.ts` 对应原生 `interpreters/src/discovery.rs`、`platform/src/discovery.rs` 和共享目录批次。保留旧 app、系统、PATH、自选目录及多个 Cellar。Ruby 另扫 /opt/local/lib。MacPorts 数字后缀按语言过滤，多版本链接先匹配文件名再解析真实路径。Perl 限定 5 系列数字版本，避开同前缀无关程序。Ruby 用 -v，Perl 用 --version，在程序父目录运行，以隔离环境检查输出。2–5 段数字按共有规则规范化。共享缓存按规则、程序与指纹验证成功结果。实机日志及夹具覆盖 stderr、坏输出、非零退出、重试、链接去重、同版异路径、重开命中及替换失效。已知路径发生替换时不能沿用旧指纹。
- **R3 软件来源。** 原版 `c73fbfa9` 和 `043533fa:scripts/brew-info-json-fallback-test.ts` 的部分失败保留语义见共享 Brew 查询。Ruby 先搜版本公式再并查基础包，Perl 直接查基础包。两个来源选择保留在各模块会话内。无 Static 或 SDKMAN，发布页 URL 沿用原版。MacPorts 核实名称、类别词序和描述，再以 `port installed` 匹配各包，区分活动、未激活和未知。此处修复原版 Ruby 统一检查 erl 的误判，也保留了共用 RabbitMQ 名称覆盖。核对 CatalogOperations 到 Rust 的管理器路径、目录身份、确认、终端和刷新调用链。窗口查询使用只读夹具。原版和原生 1200 × 800 英文浅色 Perl 的 Port 截图都按 5.38.4、5.34.3 排列，两行显示 Install。真实程序在 Service 中可见，夹具的包安装状态独立于程序发现。
- **R4 消费者。** 现有 Ruby 引导预设包含 Node、Nginx、MySQL、PostgreSQL、Redis。Perl 没有独立预设。共用启动组通过 groupProjects 只读服务项目，以 ID 和期望路径传给控制入口。原版 CodePlayground 使用 rb 和 pl，MCP 的查询与安装另有在线流程。当前差异未接入这两条完整链路，不能从桌面软件源推断已完成。

## 系统证据与复验范围

主线 `dist/.v1-work/rp-units.log` 的发现 3 项、应用 18 项、project_actions 5 项、project_terminal 4 项、core 43 项、platform 23 项、shared 5 项通过。另有一个无关 Go 归档用例忽略。独立用上述临时环境复跑已编译产物，provider 1 项、Port 4 项、Brew 部分失败 2 项、许可 1 项和项目环境 1 项均通过。历史脚本只读。

核对 `tests/ui/verify-ruby-perl.py`、管理器夹具和主线四个 AppKit 窗口的日志、登记快照及截图。初次 XlYXPkna 的 Perl 第二项端口控件被遮住，qVPwW1GT 的 Ruby 菜单步骤超时。表单输入与滚动分步，按 58 点滚动并点击菜单后，CEWuF0XE 两份日志各 22 组步骤通过。两项目返回版本、目录、环境值和 PID，监听 PID 用 lsof 核对。第一项重启时第二项持续响应，第二项停止后第一项仍响应，跨页不干扰项目。退出后检查端口关闭，重开同数据再启第二项。两版 Perl 共用 /opt/local/bin，`exec perl server.pl` 通过进程专用启动脚本分别运行绑定版本。

| 解释器 | 第一项端口及重启前后 PID | 第二项端口及重开前后 PID |
| --- | --- | --- |
| Ruby 3.3.5、2.6.10 | 52387，95631 → 95799 | 52388，95673 → 96110 |
| Perl 5.38.4、5.34.3 | 52377，95628 → 95835 | 52378，95670 → 96132 |

## 保留项

CEWuF0XE 窗口运行早于并发修复及共享菜单修订。另核对 Projects、ProjectRow 和 ProjectMenu 的差异，菜单改为页面持有一个活动项目 ID，行销毁时仅清除自己持有的菜单。最终交互及同态差异另按视觉审查记录。

显式 Terminal 对照原版 MacTerminal.ts 只前置解释器目录。持久 .flyenv 也只导出目录。二者无法保证同目录不同版本的裸命令选择，受管服务的私有脚本结论仅限其进程环境。交互提权、外部 PID、真实停止超时、托盘与启动组全程、PATH 与别名写入、旧数据迁移及桌面终端仍需各自验收。未进行系统包安装或卸载、真实依赖变更、升级和旧版清理。后续按[共享软件源](../modules/version-sources.md)继续核验。未验 Intel Mac、Windows、Linux 或发行版。
