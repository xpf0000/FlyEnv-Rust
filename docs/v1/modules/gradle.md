# Gradle

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。原版[中文服务](../evidence/macos/original/runtime-pages/original-zh-gradle-service.png)、[英文 SDKMAN](../evidence/macos/original/runtime-pages/original-en-gradle-sdkman.png)和[其余 8 图](../evidence/macos/original/runtime-pages/README.md)。macOS arm64，依赖既有安装环境、六列表格、原版四个来源、SDKMAN 和命令环境。

| 编号 | 原始行为和验证 |
|---|---|
| GRD1 | Gradle/{Module.ts,aside.vue,Index.vue} language 19，29 图标含 3 内边距，按原版组件树仅服务与版本标签。无项目、托盘、启停开关、配置或日志。服务页显示版本/路径/备注/环境变量/别名/操作。版本页为 Static、Homebrew、MacPorts、SDKMAN、https://gradle.org/releases/ 和刷新。 |
| GRD2 | fork/module/Gradle/index.ts 和 Version/index.ts 的已安装扫描。用户目录、AppDir、PATH、Cellar、MacPorts、~/.sdkman/candidates/gradle，过滤 gradle-completion，真实路径去重。gradle --version 读取 Gradle 空格后 2 至 5 段，数字排序。沿用规则和文件指纹、失败不缓存、批量目录及环境缓存。JVM 缺失走真实诊断，不修改系统 Java。 |
| GRD3 | 版本选择、目录、打开、备注、PATH 和命令别名。Tool/path.ts:175 识别 bin/gradle 并导出 GRADLE_HOME，复用 command_env/profiles.rs，验证隔离 HOME 中 profile 和命令。 |
| GRD4 | Static 请求原版 Base._fetchOnlineVersion('gradle')。缓存 gradle-版本.zip，原版 AppDir/gradle/版本/bin/gradle。预编译包解压降一层，原版 binXattrFix 容错。现有受管根与回执校验，使用官方同名 .sha256 校验，验证执行权限、库目录、安装刷新、取消、失败、重开与卸载。 |
| GRD5 | Homebrew 精确 gradle，MacPorts 仅 ^gradle$，描述含 An open-source build system that is based on the Groovy language，/opt/local/bin/gradle 存在时显示勾。沿用目录行和 PTY 受理、失败和刷新，实际包写入只用受控夹具。 |
| GRD6 | Sdkman/index.ts 的 sdkmanOtherSearch 复用 Maven 版本列表和安装标识，无 Vendor。原版实际执行 sdk list/install/uninstall gradle。VersionManager/sdkman/setup.ts:76 复制命令时误将非 Java 一律当 Maven。保留 Native 起点按实际候选复制 gradle 的保护，避免粘贴后操作其他工具。表及命令覆盖成功、未安装管理器、失败、取消和重开。 |

c9414b56 引入，f2bdfcf0 后续修改，e3b76b06 接入 SDKMAN，c9264299 明确模块无配置和日志。043533fa^ 的 sdkman-java-parser-test 不作为 Gradle 验收，复核通用版本缓存与同步断言，补 Gradle 专项解析。ModuleOnboarding/presets.ts Java 分组联验。下载生命周期归模块 transfer，缓存文件只读入验证，失败或取消清理临时树。SDKMAN 与系统包任务由对应 PTY 持有到退出，部分刷新失败保留已完成操作。第三方构建交由原版包管理器，不实现 Gradle 构建任务。

SDKMAN 第四来源的表为名称、版本 150、是否安装 120、操作 120，无 Vendor。名称复制命令，管理器未安装时有说明与安装入口。原版 macOS 使用 Homebrew Bash 运行 SDKMAN 安装脚本，纳入 [SDKMAN 公共工作](sdkman.md)，不在实机执行未授权安装。此次 Gradle 已装版实测只查询版本。
