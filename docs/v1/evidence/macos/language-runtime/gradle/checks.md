# Gradle 的 macOS 验收

[复现环境和证据说明](../README.md) · [parity](parity.md) · [公共探针](../../module.gradle-probes.json)

原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Native 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加本轮工作区改动。

按正式入口执行 `python3 -B tests/ui/verify-language-runtime.py --module gradle --full --screenshots-dir "$OUT"`。专属实窗脚本如下，真实程序、受控响应、静态核对和跨模块共用的证据范围见复现说明。

[gradle](../../../../../../tests/ui/verify-gradle.py) · [gradle-static](../../../../../../tests/ui/verify-gradle-static.py) · [sdkman-gradle](../../../../../../tests/ui/verify-sdkman-gradle.py) · [sdkman-catalog](../../../../../../tests/ui/verify-sdkman-catalog.py) · [sdkman-actions](../../../../../../tests/ui/verify-sdkman-actions.py)

| 窗口状态 | 原版 | Native |
| --- | --- | --- |
| 1200-en-light-service | [整窗](original-gradle-1200-en-light-service.png) | [整窗](native-gradle-1200-en-light-service.png) |
| 1200-en-light-sources | [整窗](original-gradle-1200-en-light-sources.png) | [整窗](native-gradle-1200-en-light-sources.png) |
| 1480-zh-light-sources | [整窗](original-gradle-1480-zh-light-sources.png) | [整窗](native-gradle-1480-zh-light-sources.png) |
| 800-zh-dark-sources | [整窗](original-gradle-800-zh-dark-sources.png) | [整窗](native-gradle-800-zh-dark-sources.png) |

[失联时的错误](error.png)

## 正式入口和共享场景

场景对应目标索引中的同名键。标为共用的用例复测同一条公共调用链，未将受控脚本计作对系统包管理器的真实写入。

| 断言 | 行为 | 核对结果 |
| --- | --- | --- |
| `core.entry` | GRD1 | Gradle　正式侧栏中打开模块，首项为 Service。从侧栏选择 Gradle 默认显示服务安装表，随后切到版本。三个尺寸原版和 Native 窗口均只含这两个主页签。 |
| `core.failure` | gradle.runtime-installations | Gradle　扫描候选被移走后执行环境操作，未产生受管路径。恢复程序并重扫后，同一行可以设置环境。 |
| `core.scope` | GRD1 | Gradle　核查固定提交的 src/render/components/Gradle/Module.ts、实际渲染页和模块定义。隔离窗口使用受控版本输出，专属用例另核对Gradle 9.4.1 与私有 SDKMAN 根。 |
| `ui.frame` | GRD1 | Gradle　三组整窗均定位到 Gradle 版本页。800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色都核对四个来源和受管表格。 |
| `ui.controls` | gradle.runtime-installations | Gradle　已装表核对首末行、操作菜单、备注编辑和路径按钮。按 Esc 放弃编辑，切侧栏后表头仍可定位，未额外生成按行的启停开关。 |
| `ui.extras` | GRD1 | Gradle　按原版 1200pt 英文窗口核对模块及版本来源的可见次序为 Service、Version、Static、Homebrew、MacPorts、SDKMAN。未显示不适用的通用来源。 |
| `interaction.nested` | gradle.runtime-installations | Gradle　服务表打开备注编辑，输入 do not persist 后 Esc 取消，偏好逐字节不变。再开目录选择层关闭及返回，折叠侧栏后仍可操作同一行。 |
| `panels.native` | gradle.scan-directory-preferences | Gradle　只在当前窗口选择私有目录，连退两次不改偏好，添加 7.10.1 再换为 7.9.2，关窗看见新行，移除后行消失。 |
| `messages.error` | gradle.runtime-installations | Gradle　执行文件失联时只出现一条 notice-error，旧 message-error 为零。顶部距窗 16pt，横向中心误差小于 1.5pt，中英文内容分别核对。 |
| `messages.lifetime` | gradle.runtime-installations | Gradle　英文操作失败手动关闭，中文操作失败等待自动消失。再等 450ms 没有重复提示，恢复后再次操作生效。 |
| `installations.first` | gradle.runtime-installations | Gradle　1200pt 窗口使用没有预选项的目录，首次检查前没有点击版本行。另验 800pt 的有效首选和 1480pt 的已失联首选，显示回退不改原偏好。 |
| `installations.coexist` | GRD2 | Gradle　两份可用程序按 2.10.0 和 2.9.1 枚举，结合实机程序区分可发现、可执行及正在运行。在系统路径、SDKMAN 及 AppKit 所选目录比较 --version。临时目录新增 7.10.1 后替换为 7.9.2，关窗后列表反映新路径。 |
| `installations.path` | gradle.runtime-installations | Gradle　实际链接在隔离数据根 command-env/env/gradle 存在。移走程序时点击不写，恢复并刷新后才成功。登录 Shell 和别名参数另见共用环境测试。 |
| `installations.rows` | gradle.runtime-installations | Gradle　同状态服务页依次核对版本、路径、备注、环境、别名和行操作，首行与末行和表头对齐。专属反例为空、有效及失联偏好分别进入，版本不可点击。改变测试程序一份后只有目标再次执行，旧值不挤掉未变更的行。 |
| `versions.catalog` | GRD4 | Gradle　版本页首次进入核对默认来源，切换后只更新目标控制器。真实 9.4.1 ZIP 下载、校验和安装通过，SHA256 为 2ab2958f2a1e51120c326cad6f385153bb11ee93b3c216c5fccebfdfbb7ec6cb，实际可执行文件可被发现。 |
| `versions.change` | GRD4 | Gradle　安装、停止或确认移除后核对实际行和剩余文件。真实 9.4.1 ZIP 下载、校验和安装通过，SHA256 为 2ab2958f2a1e51120c326cad6f385153bb11ee93b3c216c5fccebfdfbb7ec6cb，实际可执行文件可被发现。切断来源后仍能经本地有效身份移除。未获受管回执的同名目录不能据版本号删除，安装失败不发起自动再次发布。 |
| `static.initial` | GRD4 | Gradle　首帧时，相同进度组件在接收 0 B 和 1.0 KiB、总量未知时的填充均为 0pt，未显示完成。 |
| `static.partial` | GRD4 | Gradle　接收中时，可控输入 25% 时读到 44.5/179pt，完成时 179/179pt。独立分段传输在 1/4 字节时为 25%。实际发行档案另按本模块的安装用例核对。 |
| `static.cancel` | GRD4 | Gradle　取消与恢复时，公共下载器坏缓存进入一次真实重取，取消后无发布。实窗 .NET 重入后仍见解压，Zig 取消解压保留缓存。模块专属验证为真实 9.4.1 ZIP 下载、校验和安装通过，SHA256 为 2ab2958f2a1e51120c326cad6f385153bb11ee93b3c216c5fccebfdfbb7ec6cb，实际可执行文件可被发现。 |
| `packages.partial` | GRD5 | Gradle　PackageCatalog 公共探针保留成功包、区分需信任与普通错误，未知行不能安装。从 Static 进入 Homebrew、MacPorts、SDKMAN。实窗记录 Brew 的 /^gradle$/ 和 Port 的 ^gradle$ 精确查询，官网指向 Gradle releases。 |
| `packages.trust` | GRD5 | Gradle　共用包表核对 tap 和单 formula 信任，取消不执行安装，内嵌会话结束时重读。具体模块匹配和反例为相似包没有作为 gradle 候选。包管理器失败与可用目录各自展示，切来源未触发隐式安装。 |
| `upgrade.preview` | GRD5 | Gradle　升级公共测试覆盖 stable 与 revision、链接冲突和退出后重采样，预览取消没有提交。来源适用范围以本模块的 Homebrew 查询为限。 |
| `tasks.owner` | GRD4 | Gradle　离页仍由原模块持有任务，重挂不重复执行。共用控制器检查同资源互斥和独立操作，退出后回收。切断来源后仍能经本地有效身份移除。未获受管回执的同名目录不能据版本号删除，安装失败不发起自动再次发布。 |
| `tasks.partial` | GRD5 | Gradle　分步操作分别检查写入、刷新及重试。刷新失败不重播已经完成的操作。相似包没有作为 gradle 候选。包管理器失败与可用目录各自展示，切来源未触发隐式安装。 |
| `terminal.session` | GRD6 | Gradle　TerminalProviders 共享探针及实际 PTY 测试使用相同 key、不同所有者，隐藏重连能读到原会话，停止一条不影响另一条。 |
| `cache.restart` | GRD2 | Gradle　同一私有根由独立进程重新枚举。冷、暖、替换一个候选后，累计探测次数分别为 [1,1]、[1,1]、[2,1]。第二份未修改的程序未重跑。 |
| `wire.contract` | GRD1 | Gradle　核对 src/modules/Gradle/Module.tsx 对应的注册和实际桥样本，标准请求、旧客户端和可信专属路由分开测试，错误请求与旧代结果不能替换有效状态。 |

## 不适用的入口

- `tool` Gradle 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。
- `dynamic` Gradle 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。
- `files` Gradle 只有目录选择与包、环境管理，没有配置文档的导入或同目录、异目录另存。
- `batch` Gradle 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。
- `service` Gradle Service 只显示已装工具，原清单不登记为项目服务或后台进程，未提供服务启停入口。
- `database` Gradle 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。
- `sql` Gradle 未提供 SQL 连接档案、数据库备份或恢复操作。
- `project` Gradle 该模块没有项目列表、项目登记或按项目绑定解释器的入口。
- `dependency` Gradle 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。
- `drawer` Gradle 没有项目详情抽屉。单独核对目录窗口、备注、别名、确认窗和软件包会话。
- `config` Gradle 不提供项目配置文件编辑器。版本偏好和环境写入由安装表测试核对。
- `logs` Gradle 不提供日志抽屉。安装输出属于 SDKMAN 或包管理器终端。
