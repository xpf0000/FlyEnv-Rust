# Etcd 版本管理和软件来源独立前审

审查人 `/root/etcd_sources_pre`。行为 `etcd.versions` 下的 `etcd.sources`。范围为 macOS。固定 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，FlyEnv-Rust 基线 `87109a2146cf38b7ecfa7fae3d152e2b6f1c1691`。

**前审结论 APPROVED**。先在未知主清单时从原版提取 E1 至 E7 并反馈，再逐项核对主清单。主清单接纳全部七项及下述差异处理，允许开始实现。新版基线 `src/modules/Etcd/Module.tsx` 的 versions 页只提供返回本地已安装列表的入口。共享升级、清理、受管删除和 MCP 消费链若有缺口，分别保留未完成项。本文不认定新版已实现或已通过系统验收。

## 独立清单与处置

以下路径相对原版 `src/`。公共组件通过模块注册取得 Etcd 的专属来源及路径。

1. **E1 入口与选择，REUSE**。`render/components/Etcd/Index.vue` → `VersionManager/{index.vue,setup.ts}`。服务、版本管理、配置、日志、错误日志共五页。版本页仅 Static（初始选择）和 Homebrew，保留打开 [etcd 发布页](https://github.com/etcd-io/etcd/releases) 和刷新当前来源。隐藏 MacPorts 和 SDKMAN。按模块在 `BrewStore.LibUse` 内存记录跨页选择。刷新时禁用重复请求。
2. **E2 列表和缓存，REUSE**。`render/util/Brew.ts` 的 `fetchVerion-etcd` 只持久化非空目录一小时，手动刷新清内存列表后仍可命中。重查各行 ZIP 和目标 bin，外部相同版本不能点亮 Static。单个 bin 检查失败保留该行旧状态，继续处理其余行。`render/core/Module/Module.ts` 合并并发查询，按 URL、版本、bin 三项复用下载实例。`VersionManager/static/{index.vue,setup.ts}` 数值版本降序，显示加载或空态、库名、行内进度、版本、已安装和操作。悬停 600 ms 与点击复制共用原 URL，复制有反馈。下载禁重复，切页再入仍显示原行。原版 Static 没有 Homebrew 的终端取消页脚。
3. **E3 预编译安装，ADAPT / REDESIGN**。`fork/module/ETCD/index.ts` → `Base/index.ts` 的 `_fetchOnlineVersion`，按代理设置、30 秒超时 POST 到 `https://api.one-env.com/api/version/fetch`。正文为 `{"app":"etcd","os":"mac","arch":"arm"}`，x86_64 改用 `x86`。读取响应 `data` 行里的 URL，名称 `etcd-<version>`。优先复用 `Cache/etcd-<version>.zip`，坏缓存失效后重下一次。原版 `util/Zip.ts` 调用 `unzip -q`，`util/Dir.ts` 展开子目录，目标 `AppDir/etcd/<version>/etcd`，保留 etcdctl、etcdutl 及可执行位。普通用户操作，无 sudo 和本地构建。原版缓存解压成功即返回 true，实际可缺 bin。流下载失败可返回 false，`ModuleStaticItem.runCommand` 又会将 IPC code 0 当作已安装。主清单改为隔离暂存，拒绝越界链接、覆盖和缺少有效 bin，校验后原子发布。不得在失败清理时递归删除既有版本或成员数据。下载满额不能提前打勾。按任务身份处理取消、重试及迟到结果，成功后独立刷新目录与已装列表。
4. **E4 受管卸载，REUSE**。`ModuleStaticItem` → `render/util/Version.ts` → `ServiceManager/delDialog.vue`。展示备注，可取消或确认在 Finder 定位。仅受管目录显示强制删除，二次确认展示目标，输入须精确匹配 `Force Delete`。删除范围为整个版本目录，可能包含该版本的成员数据。保留目录外配置和归档缓存。`VersionDeleteOperation.ts` 按路径合并，跨页继续，停服务前检查身份，按 bin 停对应服务，失败即止。`main/core/ManagedVersionDirectory.ts` 删除前复核真实根和目录的设备与 inode、路径归属、链接和可执行文件位置。权限失败须可见，不能清元数据。删除成立后 `VersionDeleteController.ts` 单独清该版本备注、刷新已装与静态目录并重算当前版本，附加失败不可重放删除。
5. **E5 Homebrew 来源，REUSE**。`ETCD.brewinfo` → `fork/util/Version.ts::brewInfoJson` 只查 `brew info etcd --json --formula`，无额外 tap 或版本搜索。显示 full_name、稳定版和已装状态。单公式查询异常原版回空，升级目录失败另有警告。`VersionManager/brew/{index.vue,setup.ts}` 区分未发现管理器与已发现可执行文件但检测失败，前者提供通用 Homebrew 安装终端，后者显示路径和错误。复制 `brew install etcd` 或 `brew uninstall etcd`。不得代替包管理器编译第三方软件。
6. **E6 包操作与升级，ADAPT**。`VersionManager/brew/{Controller,UpgradeController}.ts` → `main/core/{HomebrewOperationCoordinator,ForkManager}.ts` → 共享 PTY。实际执行 `brew <install|uninstall|upgrade> --formula --verbose homebrew/core/etcd` 或 `brew cleanup --verbose homebrew/core/etcd`。禁自动更新和分析，默认保留旧包。`fork/module/Brew/UpgradeCatalog.ts` 依据已装版本、receipt、tap、架构、pinned、disabled、outdated 决定可升级性和理由。确认并复核升级快照，Etcd 运行时要求手动停止。清理要求身份可信且至少两个已装版本，确认后复核指纹。清理或允许自动清理需复查 Cellar。互斥变更和受影响服务启动，终端支持切页、取消和结束确认。提交前失败释放占用，提交后结果未知保持占用，禁止重复提交。成功后刷新已装及包目录，保留当前选择、备注和用户配置，刷新失败单独报告。
7. **E7 消费者与回归，REUSE**。`main/core/{mcpToolMetadata,MCPTools}.ts` 将 etcd 纳入查询、安装和生命周期。线上列表返回版本、URL、bin 和状态。安装按版本精确匹配，空列表或缺目标须失败，调用同一 installSoft，再刷新并将结果通知界面。后审应单列该路径，核对失败不会误报安装。无需增加原版未提供的软件来源或操作。

## 历史与验证

- `860e354e` 把原版 Etcd 的 shell 移动和固定等待 300 ms 改为共享目录展开。`cbfdd104` 引入 MCP 安装后状态同步，`a9fe07d5` 改为按目标文件复核，修复相同版本不同安装路径串标。`63e1377a` 引入受管强删确认。`325e4fbf` 在普通包操作提交前检查同一安装的运行服务，`a9c8714d` 恢复共享终端，`cbdebb26` 增加保留旧版本和清理检查。
- `885e2c2b` 删除历史测试，最后保留提交 `043533fa`。`scripts/service-spawn-smoke.ts` 的 Etcd 3.6.1 断言启动三秒存活、无新启动脚本、停止后退出。该脚本写死本地数据目录，本轮只读。`scripts/brew-info-json-fallback-test.ts` 涉及多公式部分失败，本轮只读。下方的同版本不同路径测试用临时副本，仅调整 import 路径。
- macOS arm64，原版仓库根执行以下检查。六个当前脚本分别退出 0，受管删除 19 项通过。包测试覆盖单个无效候选、依赖影响、并发准入、未知结果、跨页重入、旧回包、局部失败、刷新及偏好保留。历史 `static-sync.mts` 退出 0，输出 `version-manager-static-installed-sync-test: ok`。

```sh
export HOME="$(mktemp -d)"
export TMPDIR="$HOME"
for name in version-delete homebrew-upgrade-{catalog,admission,controller,transport,refresh}
do
  node_modules/.bin/tsx "scripts/$name-test.ts" || exit 1
done
git show 043533fa:scripts/version-manager-static-installed-sync-test.ts |
  sed "s#../src/render/core/Module/syncStaticInstalledFlags#$(pwd)/src/render/core/Module/syncStaticInstalledFlags.ts#" > "$HOME/static-sync.mts"
node_modules/.bin/tsx "$HOME/static-sync.mts"
```

另以 `node_modules/.bin/tsx "$HOME/probe.mts"` 直接载入原版 ETCD，临时目录含空格，Axios 适配器拦截请求，使用系统 zip、原版解压与占位可执行文件。临时 BrewBin 仅检查参数并回写固定 JSON 或退出 11。退出 0，以下为断言结果。第二条记录原版缺陷。

```text
PASS arm, cached exact paths, flattened wrapper, sibling tools, executable mode
REPRO cached zip without etcd resolves true; x86 body verified
PASS corrupt cache triggers one retry
PASS failed download resolves false
PASS exact Homebrew info argv via stub with spaces, stable and installed, failure empty
```

复现输入依次为带单根目录的 3.6.1 三工具包、只含 etcdctl 的 3.6.2 缓存、损坏的 3.6.3 缓存加一份有效响应、3.6.4 下载抛错。Homebrew 夹具返回稳定版 3.6.5 和已装 3.6.3。x86 仅模拟请求参数。未实际联网、安装软件、修改系统 Homebrew、使用用户数据或启动 Etcd。后审仍须核对新版真实入口、系统效果、失败与取消路径、跨页和重开、键鼠及确认框焦点与输入法，以及同数据、尺寸、语言和主题的截图。Linux 和 Windows 不在本次范围。
