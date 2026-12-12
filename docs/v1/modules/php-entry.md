# PHP 与 PHP-FPM 入口

固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。主审从两个 Index.vue 和 9f8dd196 拆分追到 ServiceManager、AppModuleSetup、Php、VersionManager 和 Project。先对照[原版两套主题实拍](../evidence/macos/original/php-service/measurements.md)与[升级及清理](../evidence/macos/original/homebrew-upgrade/measurements.md)。Rust 265d6a9 的问题是共享了整页与选择状态，原版共享的是安装、文件和进程所有者。保留 [php.fpm-owner](php-fpm.md) 的监管、独立私有文件和扫描性能。以下逐项 ADAPT，入口连通与子能力完整性分开核验。

| ID | 入口与验收 |
|---|---|
| PHT1 | PHP/Index.vue 与 PHPFPM/Index.vue 使用 AppModuleSetup 的 php 和 php-fpm 两个会话键。前者 PHP Projects、Service、Version、Composer、New Project，后者 Service、Version。各自默认第一项，切换卸载旧内容，返回恢复，重启重置。未实现的页面不放占位页，不把共享版顶栏当作已对齐。 |
| PHT2 | PHP ServiceManager/base.vue 依次为版本、路径、备注、环境、别名、操作。托管 PATH 蓝色，外部橙勾。没有启停列。挂载 fetchInstalled(true) 表示允许重试数据目录，Module/Module.ts:210–247 仍复用 installedFetched 和在途请求。刷新、目录更改与操作退出才另行读取。 |
| PHT3 | PHP/List.vue 的 PHP-FPM 表不带备注、无蓝色版本和路径，别名后是启停列。仅操作行忙，启停重启按所点路径。错误路径可打开，有 600ms 错误提示，缺版本不执行。首次发现共享，挂载不额外扫描。macOS 没有 2976bfdd 的 Windows FastCGI Workers 项。 |
| PHT4 | PHP/aside.vue 只管标为服务的项目，PHPFPM/aside.vue 启动按 num 去重、停止所有运行实例。开关不跳页，忙、空、初始化禁用。任一入口可见即发现，隐藏 FPM 只停止其服务。启动组标记 php-fpm 映射 php 可多选。保留逐行多路径监管。 |
| PHT5 | PHP/VersionActions.vue 菜单打开、编辑 php.ini、禁用函数、错误日志、扩展，再追加 PATH 和别名。FPM 在错误日志后追加 php-fpm.conf、FPM 日志、慢日志。配置/日志为 75% 行抽屉，扩展 80%。路径按所点行解析，PHP CLI 与 FPM 路径分开。配置保存后只对仍在运行且代次匹配的目标延时重启。04e7f0a3 保护 ini 独立缓存，03f53646 禁用函数。禁用函数、常用配置、扩展及各来源需要独立实测。 |
| PHT6 | VersionManager/index.vue 和 setup.ts 共用 LibUse.php，静态默认、Homebrew、MacPorts 和原版官网链接。PHP 专属包表另见来源清单。Composer 单独用 all.vue 的 Local、Static、Homebrew 和项目 [CP1–9](composer.md)。两入口切换不中断安装任务。 |
| PHT7 | LanguageProjects/index.vue、ProjectEdit.vue 共享项目列表，系统 PHP 或 phpBin，回退 path/bin/php。含筛选排序、快速编辑、附加端口、项目进程和日志、授权、事件清理。核对 bae40f9f 和 language-project-ports-test.ts。 |
| PHT8 | CreateProject.vue、Host/CreateProject/phpCreate.vue 和 accccd29 由创建控制器持有跨页单任务与终端，取消等退出，失败可重试。验证系统和指定 PHP 与 Composer 四组合。WordPress 的 composer.json 和 update，其他框架 create-project 后迁移。成功可打开站点编辑，不自动创建站点或登记运行项目。验证原版文件路径进入 PATH 及 CodeIgniter 大小写问题的处置。 |

复测同版本双路径、并行系列、旧请求晚到、隐藏、重开及失败隔离。静态发行只接入原版现有的预编译制品，系统版本交由包管理器处理。原版历史断言包括 043533fa 的 module-top-tabs、module-lifecycle-single-flight、startup-group、php-project-directory、renderer-operation-boundaries 和 tool-alias-path。上游断言阅读与 Vue 探针记录不能代替 Rust 实测。
