# Python 注册、已安装解释器与登记项目独立前审

基线为 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。准入两个可分别复验的子段：解释器扫描与偏好，以及 Python 项目登记。Python 项目运行、环境注入、软件包操作和模板创建均有独立条件。

## 已安装解释器

原版 `src/render/components/Python/Module.ts` 注册 `python` 至 language，asideIndex 20，isService/isTray 均为真，isOnlyRunOne 为假。`Index.vue` 默认显示 Python 项目，另外三个页签为 Service、版本库和新建项目。Service 使用公共安装表，打开时读取清单。侧栏经 LanguageProjects/ASide 控制服务项目。Python fork 的 getConfigFiles 与 getLogFiles 返回空数组。

`src/fork/module/Python/index.ts` 与 `src/fork/util/Version.ts`：

- Unix 查找 python，优先解释器相对路径 libexec/bin/python 和 bin/python3，再查询直接可执行文件、bin、sbin。读取受限深度的系统、用户登记目录、FlyEnv 应用根、Homebrew Cellar 的 python 公式版本以及命令查找结果。额外传入 MacPorts 的 /opt/local/Library/Frameworks/Python.framework/Versions。Windows 使用 python.exe、自定义和私有应用根、where.exe，带查询超时。
- 通过真实路径折叠可执行别名，按二进制执行 --version，读取 stdout 和 stderr，解析 Python 后的版本。按安装路径再去重，同一路径优先用取得版本的一项，按完整版本数字排序。共享探测成功缓存及并发合并见 `817241a3`。原版用 version !== null 定 enable，但探测错误可能给 undefined 或空值。产品只有验证成功的可执行文件才能绑定；失败行应有原因，保留其他成功项。
- macOS arm64 直接执行固定原版 Python.allInstalledVersions，新 HOME/Cache/AppDir，无管理员操作。实得 6 行：Homebrew 3.14.6、3.12.12；MacPorts 3.13.3、3.12.10、3.10.17；系统 /usr/bin/python3 为 3.9.6。两个 Python 3.12 的不同安装路径均保留，各行的实际命令输出与版本相符。Windows/Linux 分支本次只读源码。

验收需同时覆盖同一二进制的符号别名、两个相同 major.minor 的独立安装、custom dirs 及删除、失败行、按完整 bin 选择/重开、缓存刷新及失效，并在真实 Product UI 验证首次进入项目页。系统解释器不应被删除或重写；目录、备注和当前选择各自持久化。将安装行勾选作为管理偏好，项目另以其实际选中解释器和工作目录绑定。

## 登记项目

- `LanguageProjects/{setup,Project,ProjectItem}.ts` 和 `ProjectEdit.vue`、`index.vue` 按 typeFlag 独立创建列表。原存储键 `flyenv-python-projects`，另有跨语言的 `flyenv-projects-dirs`。项目 ID、路径、备注、binVersion/binPath/binBin、是否服务、启动形式/命令/文件、主端口/附加端口、环境和配置/日志路径均是业务数据。恢复 ProjectItem 时真实运行状态重新初始化，旧 PID 无法自行授权启动或停止。
- 新建在未授权时最多三条；编辑器确认后先执行 setDirEnv，失败则不入表。成功的新项目放在首行。编辑、快速编辑和删除须按实际目标和确认处理。运行实例停失败需保留登记；删除成功只移出记录、维护目录列表，用户项目和文件保持可用。`96a8f0bf`、`30c799ab`、`d8a5e65e`、`bae40f9f` 分别关联权限、项目/组生命周期及端口兼容。
- 独立从固定原版 TypeScript 提取 Project、ProjectItem 原类，在受控存储、表单、stop 和 setDirEnv 下执行 addProject/fetchProject/saveProject/delProject。确认目录环境失败保留空表，成功后可重开且读回原 ID/path，Node 列表独立，旧运行状态清除，第四个项目受限，停止失败仍保留项目。另跑原版 `scripts/language-project-ports-test.ts` 通过。宽范围 `renderer-operation-boundaries-test.ts` 在第 813 行 NTP 插件侧栏断言失败，未计作通过。
- 首段可以复用已验证的通用项目登记能力。验收要有新根→登记两个不同目录→在其中一个指定完整解释器→过滤后编辑→退出重开→取消、确认移除，核对系统解释器、项目文件、另一条记录不变。保存 revision 冲突或受管目录错误应在当前表单可见。若产品先落纯登记，.flyenv 与用户 shell 的初始化单列为差异；此时不能将纯登记计作项目进程已可启停。[公共项目行为前审](node-projects-pre.md)

## 其他原版入口与遗漏检查

| 入口 | 独立条件 |
| --- | --- |
| 版本库 | Python 页未传 hasStatic/showSdkmanLib。macOS 为 Homebrew 和 MacPorts，Linux 为 Homebrew，Windows 为 Static。brew 搜 python 加版本后缀，port 搜 python 加数字并匹配真实描述，通过 Framework 版本目录判定安装。MacPorts 安装/删除同时计算对应 pyNN-pip。Windows 静态下载 python-V.exe，解包 dark.7z，运行 python.ps1、等待指定安装目录的 MSI 完成，再执行 pip.ps1。超时、子进程、临时目录、取消、卸载及权限须按平台复验。 |
| Python PATH 与 alias | `Tool/path.ts` 使用 `PythonShim.ts`，在受管 shim 目录重建指向真实文件的同源 python/pythonX.Y 链接。Python 2 不能凭当前选择创建 python3。历史 `9f8dd196`。项目 .flyenv 与全局 shim 属不同写入范围。 |
| 新建项目 | `Python/CreateProject.vue` 复用 Host/CreateProject/python。版本表含框架/工具的指定命令，按搜索、字母分组展示。Unix 与 Windows 各有终端任务，支持目标目录、解释器、环境、命令与退出处理；部分真实命令会运行 pip、npx 等包工具。应在隔离环境分别验证，不能把选中模板算作创建成功。历史 `d2e7e999`。 |
| 项目工具与启动组 | Python 页在公共菜单额外提供 PyCharm。目录、终端、.flyenv、配置/日志、升权与项目启停分别有实际副作用。多个 isService 项目可成为启动组成员，未登记的 Python 可执行文件不能充当服务。 |
| 跨模块 pgAdmin | PostgreSql/PgAdminPython.ts 强制并行刷新 Python 安装与偏好，选原版允许范围 3.9–3.13；优先兼容的用户选择，否则取兼容的最高完整版本。Python 3.14 在前述实机可用但不符合这一固定 pin 的消费约定。 |
| 平台与历史 | `79705416`、`28373a21`、`36e08db5` 分别关联原项目入口、项目增强与公共语言项目；`860e354e`、`bc29eeeb` 关联 Linux 与 Windows 运行角色。没有从这个 Python 入口查到专用 pyenv、conda 或 uv 管理页。 |

本次未执行全局包安装、系统 PATH 改写、真实模板联网初始化、pgAdmin 安装或 Windows/Linux 桌面。以上保留单项验收。
