# Erlang

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，macOS arm64。原版 [Index.vue 项目](../evidence/macos/original/runtime-pages/original-en-erlang-list.png)、[服务](../evidence/macos/original/runtime-pages/original-zh-erlang-service.png)、[MacPorts](../evidence/macos/original/runtime-pages/original-en-erlang-macports.png)。参考 Ruby 和 Perl 现有 InterpreterModule、Node 与 Go 的同一项目页。采用公共实现加模块自己的配置和解析策略。

| ID | 原始行为与目标 |
|---|---|
| ERL1 | components/Erlang/{Module.ts,aside.vue,Index.vue} 的 language 19，29 图标含 5 内边距，Erlang 标题、服务、托盘、多实例。按原版三标签复用 LanguageProjects、ServiceManager、VersionManager，Erlang Project / Erlang 项目、Service、Version。无新增模板页，无模块级配置或日志。启动组及托盘按登记项目身份。 |
| ERL2 | fork/module/Erlang/index.ts 的 allInstalledVersions，用户目录、PATH、Cellar、MacPorts /opt/local/lib 和 AppDir，bin 为 erl。命令 erl -version，stdout/stderr 尾部 version 后的 ERTS 数字（实际为 16.4.0.6、15.2.5），不是 OTP 包号。按真实 bin 去重和数字排序，失效程序保留诊断。沿用 A8.6 批量扫描与缓存，按路径指纹、规则独立识别，失败不缓存，绑定重验，验证命中、替换和同路径。 |
| ERL3 | LanguageProjects 同项目菜单和七列，无专属 IDE 或 package 插槽。路径、端口、环境变量、日志与配置文件、双版本真实受管服务和项目级运行目录。侧栏和启动组不依赖项目页先打开，停一项不影响另一项，重开恢复，应用关停释放所有子进程。项目所有者、快编、许可和临时启动器回收沿用 LPL、LPE。 |
| ERL4 | ServiceManager/base.vue 六列，手动目录、刷新、路径、备注、PATH、别名、管理操作。Tool/path.ts 不为 Erlang 添加专用环境变量。沿用管理器目录所有权，不直接删除系统安装。版本选择由所属模块保存，版本缓存与运行服务独立。 |
| ERL5 | macOS 两个来源 Homebrew、MacPorts 和 https://github.com/erlang/otp/releases/，无 Static。brewinfo 查 erlang 和严格的 @数字及点，portinfo 限 erlang 加可选数字、The Erlang Programming Language、固定 /opt/local/lib/erlang/bin/erl。区分已安装配方和可用程序。目录和管理器行操作复用 CatalogSpec 和 PTY，受理、取消、失败、刷新、退出均由现有管理器持有。验证真实只读目录、隔离终端与程序，第三方软件构建完全留给包管理器。 |

b4850900 引入 Erlang，36e08db5 走语言项目，ade8411f 的版本探测，c9264299 补空配置日志。043533fa 的 bin-version-cache-test、version-manager-online-cache-test 和 version-manager-static-installed-sync-test 的适用断言只读核对，不引入其他平台来源。原版 CodePlayground 的 languageDetector、setup.ts、index.vue 消费已安装列表，根据 2026-12-19 用户指示，该工具已移出 V1 范围。旧键 flyenv-erlang-projects 留在旧数据副本兼容验证，未推定已导入。
