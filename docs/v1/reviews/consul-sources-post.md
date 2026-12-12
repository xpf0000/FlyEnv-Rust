# Consul 版本来源独立后审

**APPROVED**。审查人 `/root/consul_sources_post`，行为 `consul.sources`。通过范围为 macOS 已接入的预编译 ZIP、受管删除、普通 Homebrew 变更和 MacPorts 目录、私有安装命令、取消与会话重入。固定 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`、[CS1–8 前审](consul-sources-pre.md)、新版 `0df0c28868ec0a93ccf21bfe1d022ca3d052828b`。终审核对 `15e1cc209aafd242467efb33078e20b410fedf00` 上的工作区变更，包含管理器、TSX、夹具和普通窗口测试。系统 MacPorts 实际安装和卸载仍待单列验证。

## 初审 CHANGES_REQUESTED

**CS2 服务页刷新未同步已加载的 Static 行。** 原版 `src/render/core/Module/Module.ts` 的 applyInstalledVersions 在替换安装列表后调用 syncStaticInstalledFlags。`a9fe07d5` 将判断依据改为对应包的实际 bin，`043533fa:scripts/version-manager-static-installed-sync-test.ts` 覆盖同版本不同程序、程序移走和单行读取失败。初审核对的 `managedZipSource` 仅在下载和卸载后刷新，`StaticController.enter` 仅未加载时读取目录。已安装包移出后在服务页刷新，再进入已加载的版本页，仍可能显示 Uninstall，而当前表内已无可删除的身份。要求重核该包，不因外部同版程序点亮静态行。补充验证应在同一窗口移走和恢复整个安装目录，仅刷新服务表，两次返回 Static 都要核实动作。只重命名程序会改变文件指纹，不能为了复测放宽身份检查。

## 后端审阅

- **CS2–3**。核对原版 `src/fork/module/Consul/index.ts`、`src/render/util/Brew.ts` 与新版 `crates/modules/consul/src/packages.rs`。macOS 分 arm 和 x86 查询，非空列表按架构缓存一小时。严格比对社区版 URL、架构、三段版本与唯一 SHA256SUMS 条目。缓存归档复制到当前任务的暂存区并重新计算摘要。错误缓存重新下载。发布前复核根目录、缓存目录、程序版本和取消状态。只安装发布方预编译 ZIP。[预编译包实测](../evidence/macos/consul-static.md)记录了正常下载 74,527,196 字节、重开复用 ZIP、运行中替换收据后保留 PID 及新确认停服删除。重开仍需在线获取发布方摘要。
- **CS4**。对照原版 `63e1377a` 的 `scripts/version-delete-test.ts`、新版 `crates/application/src/routes.rs`、`crates/core/src/download/managed_zip.rs` 与两模块的移除回调。普通桥要求 confirmed、精确短语和不可变身份。根与安装目录按设备和 inode 核实，收据和程序按文件指纹核实，停服及移走前再次检查。Consul 拒绝删除带额外文件的目录。移走后清理失败警告和移走前错误分开报告。共享提取保留 Etcd 的收据格式、独立归档布局和停止逻辑。旧确认、缺程序、未知内容、重复提交及撤销暂存均有 Rust 断言。
- **CS5–6**。对照原版 `12a16b4e`、`VersionManager/brew/setup.ts`、`ModuleHomebrewItem.ts` 和 `src/fork/util/Version.ts`。新版先检查 `hashicorp/tap`，缺少时要求确认，成功后重新查询。允许裸名和声明的 tap，按原版只查 `consul`，不做版本族搜索。普通公式变更核实管理器路径和行，经过[公共变更协调](homebrew-mutation-post.md)。添加 tap 自身只确认短命令，执行时重新定位 Homebrew，不能据此认定该动作也固定了管理器路径。
- **CS7–8**。对照 `Consul.portinfo`、`portSearch`、`VersionManager/port/setup.ts` 和 `043533fa:scripts/bin-version-cache-test.ts`。仅接纳限定名称与描述，按单次查询内的程序名去重，实时比较 `/opt/local/bin/<name> version` 与行版本。探测失败的行标记未知，保留成功的兄弟行。普通安装扫描继续复用既有文件指纹缓存。命令通过现有 PTY 调用管理器，先 clean，失败即止。未引入隐式停用 libuuid、变更其他系统软件或第三方编译流程。

## 返修与普通窗口复核

核对 `tests/ui/verify-consul-sources.py`、`tests/fixtures/server-catalog/manager.py` 和 `/tmp/flyenv-consul-sources.fcAJeKYa/run.log`。首次 `rKC7x4JI` 在等待条件返回数字 0 时失败，改为布尔判断。复跑三次普通窗口共 15 段通过。

1. **CS1–3 已关闭初审问题。** `PackageSources` 默认启用 Static。仅 `managedZipSource` 传入 refreshOnEnter，Consul 和 Etcd 在返回页面时重新核实本机身份，一小时缓存内无需重复请求远端版本列表。第一窗口从普通侧栏进入，macOS 剪贴板含 2.1.1 官方链接，使用预置 ZIP 安装并运行实际程序读取版本。移走整个安装目录后刷新服务表，原行消失，返回版本管理显示 Install。原目录移回后重复刷新，恢复 Uninstall。原收据和程序指纹检查未放宽。
2. **CS4**。第二窗口从磁盘重读两个版本的选择和备注。首层出现 Release test，第二层尾随空格无效。返回取消后程序存在，重进输入清空，正确短语后确认。目标目录消失，ZIP 摘要不变，当前版本改为另一程序，只保留 Keep。第三次启动仍保留同一偏好。未在这次 Consul 窗口复测非当前版本删除、无候选时删除或清理残留警告。共享回归另见 [Etcd 版本来源后审](etcd-sources-post.md)。
3. **CS5–8**。私有 brew 首次提示添加 tap，取消无写入，确认后仅一次写入，未搜索版本族。复制为简短的 `brew install hashicorp/tap/consul`。安装与卸载分别确认私有管理器的实际路径、公式和参数，隐藏终端后核实标记与行操作变化。MacPorts 的 1.22.7 行复制私有前缀的两行无提权命令，取消后未运行 clean，切页重入仍选中 MacPorts。系统前缀按代码复制 `sudo port` 两行，执行时固定绝对路径。未在本次测试操作系统管理器。

**CS8 补测通过。** `/tmp/flyenv-consul-sources.g463skFD/run.log` 的三个窗口共 17 段通过。核实新增脚本先取消、后确认私有命令，断言 `port clean -v consul` 和 `port install -v consul` 各一次，产生夹具标记并在命令退出后重新搜索。未在系统前缀写入程序，目录行仍显示 Install，符合实时版本判定。该补测只证明私有管理器的命令、刷新和展示，未执行 Consul 的 MacPorts 卸载或提权。

**同状态视觉。** 逐对检查[原版七态](../evidence/macos/original/consul-sources/README.md)与 `fcAJeKYa` 的七张英文浅色截图。七个 Static 版本排序一致，安装后仅第一行出现勾选与 Uninstall。Homebrew 与 MacPorts 未安装格均空白，表头和蓝色行操作对齐。两层确认包含备注、目标、警告、输入框和按钮状态。原生页卡片略高于原版起点，字重、遮罩、按钮颜色及焦点描边仍有差异。两个临时目录长短不同，原版目标分两行，当前截图一行。未据此判定超长路径、暗色和中文输入法均已通过。

**证据边界。** `dist/.v1-work/consul-manager-tests.log` 记录 50 项常规通过及 6 项忽略。`dist/.v1-work/consul-style.log` 记录原生检查、三个 crate 的 Clippy 和架构反例通过。审查人只读复核变更、原版与历史断言、证据、日志和图片，未另行执行 Cargo、GUI、网络下载或系统包操作。Intel Mac、系统管理器写入、代理偏好、Homebrew 升级清理、缺管理器引导及 MCP 消费者不在本次通过范围内。
