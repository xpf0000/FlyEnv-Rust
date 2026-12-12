# Consul 版本来源独立前审

**APPROVED**。审查人 `/root/consul_pre`。行为 `consul.sources`，限 macOS。固定原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，交叉核对时 FlyEnv-Rust 基线 `2fe5b9022f8531777ced69969ab3d6594a291a57`。

先从原版源码、历史提交与测试独立提取 CS1–8，向主审反馈后再核对 [Consul 主清单](../modules/consul.md)、[原版调查](consul-pre.md)和 [Etcd 版本来源后审](etcd-sources-post.md)。原清单列出三个来源，未细分 tap、MacPorts 的安装判定和脚本副作用、缓存与删除身份。主审已接纳以下处置。批准按此范围开始实现，系统行为和视觉证据另做后审。

## 入口及预编译版本

- **CS1 · REUSE**。原版 `src/render/components/Consul/Index.vue` 传入 `has-static` 和 [安装页](https://developer.hashicorp.com/consul/install)。`VersionManager/{index.vue,setup.ts}` 在 macOS 顺序显示 Static、Homebrew、MacPorts，不显示 SDKMAN。首次用 Static，之后取模块会话内的 `BrewStore.LibUse.consul`。官网按钮打开安装页，刷新只作用当前来源，忙时禁重复。
- **CS2 · REUSE / ADAPT**。`src/fork/module/Consul/index.ts` 调用 Base 的 `_fetchOnlineVersion('consul')`，按代理设置向 `https://api.one-env.com/api/version/fetch` 发送 30 秒超时的 POST。正文为 `{"app":"consul","os":"mac","arch":"arm"}`，x86_64 用 `x86`。使用响应 data 行提供的 URL，名为 `Consul-<version>`。原版缓存为 `Cache/consul-<version>.zip`，安装标识是 `AppDir/consul/<version>/consul`。`src/render/util/Brew.ts` 对非空列表按 `fetchVerion-consul` 持久化一小时，手动刷新清内存后仍可命中。命中要核实各行 ZIP 及目标 bin。空列表离页再入应重试。原生缓存还需区分架构，避免复用另一架构的发行清单。`a9fe07d5` 修正 `syncStaticInstalledFlags.ts`，外部同版程序不能点亮静态行，某项检查失败保留旧值并继续兄弟项。
- **CS3 · ADAPT**。`VersionManager/static/{index.vue,setup.ts}` 按版本降序，表头和行高均 59，显示加载或空态、库名、进度、版本、已安装和操作。悬停 600 ms 提示原 URL，点击复制并反馈。下载期间行禁用，原版无终端取消页脚。`src/render/core/Module/{Module,ModuleStaticItem}.ts` 按 URL、版本、bin 复用在途项，切页不丢任务。`Base.installSoft` 优先解压缓存，损坏后重新下载，`src/fork/util/Zip.ts` 对 ZIP 调用 unzip。只安装预编译发行包。原版可能在解压后缺 bin 或 IPC 成功但数据为 false 时误报安装。原生应验证发布方摘要、版本与实际程序后再提交，失败只清本次暂存，重试和迟到结果不得覆盖已安装内容。目录与已装列表各自刷新，明确代理错误、缓存离线限制及实际下载和预置归档的验证差别。
- **CS4 · REUSE / ADAPT**。`src/render/util/Version.ts` → `ServiceManager/delDialog.vue` → `VersionDeleteOperation.ts` → `src/main/core/ManagedVersionDirectory.ts`。保留备注、取消和 Finder。只有可信受管安装可进入第二层，输入须精确匹配 `Force Delete`。按目标路径合并，跨页继续。`63e1377a` 要求停服前及删除前复核打开时的身份，按 bin 停对应实例，失败即止。原生不可变快照需覆盖真实根、目录、bin 和安装收据。换根、换目录、替换收据后刷新列表不能使旧确认指向新安装。缺 bin、断链不允许强删，刷新后未安装行只给安装操作。不得删除已有未知内容、目录外配置、数据及归档。清理失败须区分提交前与提交后，说明残留路径和恢复方式。提交后 `VersionDeleteController.ts` 独立清对应备注及刷新两个列表，附加失败不重放删除。复验双版本删除当前与非当前、回退首个有效版本、无候选时清空及重开持久性。

## Homebrew 与 MacPorts

- **CS5 · ADAPT**。`12a16b4e` 的 `VersionManager/brew/setup.ts` 在管理器可用且首次列表为空、未设置 `consulBrewInitiated` 时，并行查询和调用 `Brew.addTap('hashicorp/tap')`。原版先检查 brew tap，已存在返回 1，新添返回 2 时再查。回调直接记录标记且重查可能撞上在途请求。原生应允许只读查询，缺 tap 时明确说明并在用户确认后才调用包管理器添加。拒绝或失败不得当成已安装，成功后确保一次新查询。`Consul.brewinfo` 仍只查询 `brew info consul --json --formula`。取 full_name、versions.stable 和 installed 数组，单公式异常原版可能返回空。区分缺管理器、检测失败和空库，核验通用安装引导及错误路径。
- **CS6 · REUSE / ADAPT**。`ModuleHomebrewItem.ts` 和 `brew/setup.ts` 提示及复制 `brew install <full_name>` 或 `brew uninstall <full_name>`。无 PHP 专属来源冲突判断。通过 `brew/Controller.ts`、`HomebrewOperationCoordinator.ts` 和 `ForkManager.ts` 执行普通变更，参数为动作、`--formula --verbose` 和公式，裸名补 `homebrew/core/`，保留明确的 tap 前缀。保留原生确认和固定管理器入口，复核具体行及 Cellar，按共享逻辑保护相关服务，处理终端重入、取消、未知结果及刷新失败。原版另为已安装公式加载升级目录、显示错误、升级预览和清理旧版，须按[共享包操作](homebrew-mutation-post.md)及相应专项分别验收。
- **CS7 · REUSE**。`Consul.portinfo` → `src/fork/util/Version.ts::portSearch` 使用 `port search --name --line --regex` 和正则 `^consul\d*$`，原版的外层引号由 macOS zsh 消费。仅接纳描述含 `Consul is a distributed service mesh to connect, secure, and configure services across any runtime platform and public or private cloud` 的行。按制表符取名和版本，版本降序，同名不同版本分开。仅当 `/opt/local/bin/<name>` 存在且实时运行其 `version` 提取的 v 后版本与行完全相等才标记安装。原版查询异常可回空。测试涵盖近似名称、无关描述、版本不等、命令失败和二次查询时二进制变化。
- **CS8 · ADAPT**。`VersionManager/port/{index.vue,setup.ts}` 未发现 MacPorts 时显示帮助。悬停 600 ms 或点击库名分别提示和复制两行命令，先 `sudo port clean -v <name>`，再 `sudo port install -v <name>` 或 `sudo port uninstall --follow-dependents -v <name>`。Consul 无附加包。原版实际执行模板 `static/sh/macOS/port-cmd.sh` 还按架构调用 sudo 并先强制停用 libuuid，涉及其他软件，归共享特权操作单独裁决，禁止隐式执行。遵循用户确认与包管理器边界。全局 MacPortsSetup 管在途终端、跨页重挂、取消、完成确认、环境复查与刷新。需核对真实退出结果，终端发送成功不能作为安装成功的证据。

## 历史回归与验收边界

只读核对 `043533fa` 中的 `scripts/bin-version-cache-test.ts`、`version-manager-online-cache-test.ts`、`version-manager-static-installed-sync-test.ts` 与 `brew-info-json-fallback-test.ts`，均于 `885e2c2b` 删除。前者明确 Consul 的同步探测只属于 MacPorts，已装扫描仍走原有缓存。后者覆盖多公式失败降级，不能用来证明 Consul 的单公式异常重试。固定提交仍有 `scripts/version-delete-test.ts`、`version-delete-ui-test.ts`、`homebrew-package-runner-test.ts` 和 Homebrew 升级系列。对照现有独立后审，CS2 与 CS4 已纳入空目录重入、跨架构缓存、删除身份、部分失败、选择回退的回归要求。

`src/main/core/{mcpToolMetadata,MCPTools}.ts` 另有 Consul 线上版本与安装消费者。原版按指定版本重新查列表，空列表或缺目标报错，安装后刷新并将已装列表通知渲染端。该消费者和普通 UI 应共享安装身份与终态，单列验收。后审需对照同尺寸、主题、语言、数据和状态的原版与原生截图，核对键鼠、焦点、剪贴板、离页重入和应用重开。本次仅阅读源码和测试断言，未运行 GUI、Cargo、网络下载、真实包操作或第三方构建。
