# macOS 项目环境独立前审

**APPROVED**。审查人 `/root/etcd_visual`。固定原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，独立工作树起点 `4bfa7a715bc9c0e0af7362f5542edee78b44c42b`。先从原版独立提取 E1–E8 并发送，再与主审交换清单。主审确认 E1–E4、补齐 E5–E8。批准先接入项目文件入口。自动生成、目录授权和 shell 初始化分别追踪，不能用打开抽屉的结果验收整条链路。

## 已有原版实拍

[菜单](../evidence/macos/original/bun-deno/project-actions/original-bun-menu.png)的 Project Environment 位于 Run in Terminal 和 Copy Project Folder Path 之间。[原版抽屉](../evidence/macos/original/bun-deno/project-actions/original-bun-env.png)从右侧覆盖 75% 窗口，1200 × 800 下从 x=300 开始，宽 900。路径栏、编辑器、底栏分别高 55、685、60。左上关闭与完整路径，底部四个工具，后两项成组。英文浅色窗口内编辑器为深色。原版离屏探针加载真实 Vue，代入测试目录和内存文件。[复现和 DOM 读数](../evidence/macos/original/bun-deno/project-actions/README.md)覆盖 Bun 停止、Deno 运行两态。未通过这些截图验证真实文件写入、弹出系统选择器或终端加载。

## 原版调用链及对齐决定

以下组件路径相对原版 `src/render/components/`。本节依据源码和历史断言，和上面的实拍分开。

### E1–E4 · 当期项目文件入口

1. **E1 · 目标与入口**。`LanguageProjects/index.vue:295–312,498–509` 和 `config.vue:1–76` 对每一行提供“项目环境”，包含非服务项目、运行中项目及没有自定义配置的项目。文件固定为项目目录下的 `.flyenv`，使用当前模块标识。与另一个按 `configPath` 是否非空决定的 ConfigViewer、运行参数中的 `envFile` 分开。没有配置文件列表、默认恢复和常用设置页。中英文沿用 `src/lang/{zh,en}/{nodejs,conf,base}.json`，键为 `nodejs.projectEnvSet`、`conf.open/save/loadCustom/saveCustom`。
2. **E2 · 读取和边界**。`Conf/setup.ts:92–106,234–293,343–362` 在挂载及禁用状态变化时取文件。空路径、文件不存在，或路径按完整目录段落在 `/etc`、`/private/etc`、`/opt/local` 时禁用四工具，显示只读的 `base.configNotFound`。存在的零字节文件可编辑。打开抽屉不创建文件。Monaco 默认语言为 ini，自动折行关闭。`src/main/core/AppNodeFn.ts:700–756` 的普通 UTF-8 读取失败可能回空，不能据此重写原文件。按主审决定沿用 Rust 受管文件键和 revision，按模块与项目 ID 重取目录，校验路径、软链接及读写目标，区分缺失、空文件、读取失败、外部修改和项目已变更。沿用通用文件保护，禁止借文件入口提权或绕过专属 hosts 写入。
3. **E3 · 显示与保存**。`Conf/setup.ts:134–181,249–279` 的 Open File 实际在 Finder 中显示文件。保存支持 Cmd+S，内容变化时保存图标有圆点，未改不写，写入成功才更新基准、清标记并提示。`src/render/util/NodeFn.ts:292–304` 只接受明确成功。原版抽屉关闭即销毁编辑器，新版保留草稿放弃确认及冲突保护。原版通用保存逻辑可能在 800 ms 后尝试重启当前运行且不忙的模块安装项，取决于 `src/render/store/brew.ts:63–125` 的模块和当前版本。Bun、Deno 注册的 isService 为真，不能用探针替身推断真实运行状态。此处没有按项目 ID 触发的重启。主审决定让文件保存与进程控制隔离，保存不重启项目或其他服务。
4. **E4 · 加载和另存**。`Conf/setup.ts:201–223,315–336` 使用系统选择器。加载单个文件，显示隐藏项，超过 5 MiB 拒绝，等于上限可读。这个上限针对加载自定义文件。原版加载时替换编辑器和比较基准，直接保存可能因相同内容跳过。主审采用草稿语义，加载不改原文件或原基准，明确保存才写回。另存输出当前编辑内容，取消不写，成功不切换项目目标或清除原稿改动。原版允许隐藏项、建目录和覆盖确认，默认名 `apache-custom.conf`，筛选扩展名由调用处固定传入 `ps1`，在 macOS 亦如此。二者都是选择器参数，项目文件名仍为 `.flyenv`。若调节选择器默认值需在后审记明。

### E5–E7 · 生成、授权和运行边界

5. **E5 · 首次生成与更新**。`LanguageProjects/ProjectEdit.vue:375–394,436–470` 的新建表单默认系统版本、空的 binVersion / binPath / binBin、服务开启、命令为空、主端口 3000、环境 none。按有效的完整程序路径选择版本。普通新增在 `Project.ts:271–294,347–540` 先检查数据目录，按需同步 RoadRunner 配置端口，再处理文件，等待 setDirEnv 就绪后才将记录插到首位并保存。
   - macOS 首次使用系统版本写空文件。指定版本按安装根 binPath、其 bin、其 sbin 的顺序收集存在的项。首次有可用项时写 `#!/bin/zsh` 和下一行 `export PATH="<目录以冒号连接>:$PATH" #FlyEnv-ID-<项目ID>`，无尾换行。全缺失时原版不写新文件。已有文件则整体 trim，按换行分割，删除空白行与包含本项目标记的行，保留其余内容。指定版本有可用项时在末尾追加本项，不补首行。切回系统只移除本项。原版 macOS 文件异常提示后仍可能继续后续步骤，后审必须单独核对实际文件结果。验证同目录多项目、特殊字符、路径不存在及读取失败，避免误覆盖用户内容。
   - `Project.ts:184–214,319–346` 完整编辑先停，失败不覆盖，成功保存后异步更新目录环境并按原运行状态恢复。删除先确认且必须停成功，随后移除记录和目录授权，不删项目文件。改路径及多个项目共用目录时需检查旧授权与其他引用。`index.vue:575–609` 快编更换程序才更新环境，RoadRunner、Swoole CLI 另有专属同步。运行中改版本或主端口才触发重启，单改备注不触发。
6. **E6 · 目录与 shell 另项集成**。`LanguageProjects/setup.ts:8–14` 首次创建模块存储时初始化目录与项目。`Project.ts:295–318,486–529` 用跨语言的 `flyenv-projects-dirs`，macOS 按换行序列化，先保存，再同步允许目录，成功才调用 `Tools/ShellInitController.ts` 的 ensure。并发初始化共用在途请求。目录初始化或 shell 初始化返回失败时回退这次新增的目录并重同步，先前已有目录保留。回退范围不含已写的项目文件。
   - `src/fork/module/Tool/{init,shellProfiles}.ts` 分别管理 AppDir 父目录下的 `bin/.flyenv.dir` 与 BaseDir 下的 `shell/flyenv.sh`。macOS 只更新 `.zshrc`，移除旧 helper 引用，按路径转义并避免重复追加。`static/sh/macOS/fly-env.sh` 在首次加载和 chpwd 时检查目录清单，优先 `~/Library/FlyEnv`，再查 `~/Library/PhpWebStudy`。按摘要复用清单，只在 PWD 精确匹配授权目录时加载存在的 `.flyenv`。这属于用户 shell 行为。文件抽屉不求值、执行内容或改写全局 PATH。后续只在隔离 HOME、数据根和测试目录验证。
7. **E7 · 运行环境及语言差异**。`src/fork/module/LanguageProject/index.ts:117–159` 独立处理 none、specify 和 file。指定文本或文件按行解析键值及 export 形式。`src/fork/util/{ServiceStart,MacTerminal}.ts` 使用工作目录、进程环境和存在的 binBin 的父目录，未直接读取项目 `.flyenv`。终端本身的 shell 初始化另计。服务启动注入的父目录与 E5 的三个候选目录有不同用途。
   - Bun、Deno 等共享项目表和抽屉。Node 的 `Nodejs/projects/index.vue` 另有 package.json 入口。PHP 在版本选择中取 phpBin 或 bin/php。RoadRunner 有主配置同步，Swoole CLI 有专属命令预设和进程环境。Flutter 的 `CreateProject.vue:527–545` 与 `EditProject.vue:530–542` 单独保存记录再调用 setDirEnv，新增为非服务项目。公共文件入口不承担这些语言专属的启动和创建操作。

## E8 · 历史修复及后审验证

- `42dce943` 引入数据目录门槛和 ShellInitController。`043533fa:scripts/site-data-directory-test.ts:37–47` 是 `885e2c2b` 删除前的回归，要求就绪在写项目文件之前，等待 setDirEnv 在新增持久化之前。固定原版的 `scripts/renderer-operation-boundaries-test.ts:430–468` 检查控制器隔离及数据目录、专属配置、文件、目录保存、目录初始化、shell 初始化六阶段计时。
- `f84aed13` 保护停止失败后的编辑及删除。`bae40f9f` 的 `scripts/language-project-ports-test.ts` 涵盖无效快编保持输入、Esc 回滚及无效操作不写。`96a8f0bf` 收紧 macOS 配置目录权限，该提交的 `scripts/unix-generic-hosts-write-test.ts:94–117` 覆盖规范化系统路径及普通写入。`93c04fd0` 的 `scripts/shell-init-test.ts:94–111` 检查 macOS 两次初始化只有一条引用且不创建 bashrc。
- 此次用 git log、git show 和固定检出源码核对历史，复看已采集原版图，未执行原版脚本或操作用户文件。后审先验真实入口、缺失与空文件、受保护及替换路径、四工具、上限边界、取消、草稿冲突、保存重开和项目 PID 不变。E5 自动生成及 E6 目录与 shell 需独立给出隔离实测、失败结果和恢复证据。
