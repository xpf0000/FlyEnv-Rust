# PHP 双入口和行操作后审

独立 reviewer php_entry_post 对照固定 c39c72d、[清单](../modules/php-entry.md)、变化文件与[窗口记录](../evidence/macos/php-entry.md)，php_table_visual 核对原版同状态截图。

- PHT1 的两个会话页签独立，PHP Projects 和 New Project 仍待接入。PHT2、PHT3 的有效行通过，FPM 错误行的菜单和环境状态与原版仍有差异。
- PHT4 发现隐藏 FPM 后进程仍运行。php_hide 补可见性回归与精确停止。隐藏 PHP 保留运行池，隐藏 PHP-FPM 只回收其受管池。保留入口写入失败的提示，不自动重放已完成的停止。
- PHT5 实际菜单中已验证两个文件、禁用函数和三种日志，扩展另审。组件夹具的完整菜单仅用于视觉复核。PHT6 默认静态和两个来源复用通过。版本来源与删除见 [PHS](php-static-post.md)、[PHB](php-package-catalog-post.md)。
- PHI1、PHI2 的私有文件与正常状态通过。补测错误配置、符号链接、同版本其他目录、未配置、空文件、轮转后的过期清空和重新确认。Finder 实际选中另验。仅允许受管目录的 .log，保留 Rust 文档权限差异。
- PHI3、PHI4 新数据路径通过。首次实测嵌套 ini 后勾选丢失，独立挂载 DisabledPanel 后返回保留搜索、勾选，指定行落盘且无池重启。旧数据候选导入另验。

PHT7 接入默认 PHP Projects，PHP-FPM 独立管理池。见[项目独立复审](php-projects-post.md)及[窗口和 CLI 证据](../evidence/macos/php-projects.md)。外部 PID、终端授权、真实托盘和旧数据仍未验。

PHT8 的 PHP 创建入口已接入。phpn_gallery 独立核对两种语言和默认应用入口。见[新建项目后审](php-create-post.md)和[窗口、PTY 与站点证据](../evidence/macos/php-create.md)。系统目录面板及在线分支仍待验。
