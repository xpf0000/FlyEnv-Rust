# 原版 PHP 项目

固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，隔离 Electron 渲染 PHP/Index.vue 和原版 LanguageProjects。侧栏留空，项目和软件列表为受控输入。无用户数据读写、系统软件变更、实际进程或 Helper 操作。

```sh
python3 -B tests/parity/original-renderer/php-projects-probe.py --screenshots-dir OUTPUT
```

| 状态 | 英文浅色 1200×800 | 中文深色 900×800 |
|---|---|---|
| 默认标签 | [项目](original-en-php-projects.png) | [项目](original-zh-php-projects.png) |
| 新增 | [面板](original-en-php-projects-add.png) | [面板](original-zh-php-projects-add.png) |
| 选择 CLI | [版本](original-en-php-projects-cli.png) | [版本](original-zh-php-projects-cli.png) |
| 行菜单 | [操作](original-en-php-projects-menu.png) | [操作](original-zh-php-projects-menu.png) |
| 双击快编 | [行内选择](original-en-php-projects-quick.png) | [行内选择](original-zh-php-projects-quick.png) |

[实测 DOM](php-projects-renderer.log)。默认第 0 项，五个标签。两行分别为带主端口 8080 和一个附加端口的服务、无链接的非服务。列宽按顺序为 80、300、100、160、80、110、110，总宽 940，右侧需横滚。新增面板宽 550，标题高 55。默认端口 3000。两处下拉均为环境、8.4.23 的显式 bin/php84 和 8.3.32 的回退 bin/php，过滤禁用项。

原版 scripts/language-project-ports-test.ts 已在固定源码实跑通过。独立前审另复跑 043533fa 保存的 macos-custom-terminal-test.ts 和 site-data-directory-test.ts，终端与 Helper 为受控边界。
