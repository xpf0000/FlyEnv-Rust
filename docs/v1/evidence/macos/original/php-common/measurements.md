# macOS 原版 PHP 常用设置

固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。在 macOS arm64 执行 `python3 -B tests/parity/original-renderer/php-common-probe.py --screenshots-dir OUTPUT`。隔离 Electron 运行 PHP 和 PHP-FPM 的原版组件、菜单、Vue 观察器、Monaco、Element Plus 及 localStorage。沿用[入口夹具](../php-service/measurements.md)，以内存模拟 PHP IPC、版本、文件对话框和文件系统，删除夹具内的 php.ini.default 以复现 macOS 新用户状态。没有执行真实证书复制、系统对话框、配置写入或服务重启。

| 状态 | 英文浅色 1200 × 800 | 中文深色 900 × 800 |
|---|---|---|
| 常用设置初始布局，已有 .default 的对照 | [三列](../php-service/original-en-php-ini-common.png) | [两列](../php-service/original-zh-php-ini-common.png) |
| 打开 log_errors 下拉 | [Off / On](original-en-php-common-select.png) | [Off / On](original-zh-php-common-select.png) |
| 活动草稿滚动到底部 | [文件选择后](original-en-php-common-bottom.png) | [文件选择后](original-zh-php-common-bottom.png) |
| 切回源码，未保存 | [php.ini](original-en-php-common-draft.png) | [php.ini](original-zh-php-common-draft.png) |
| PHP-FPM 加载默认配置 | [php-fpm.conf](original-en-php-common-fpm-default.png) | [php-fpm.conf](original-zh-php-common-fpm-default.png) |

## 尺寸

下列数值为 CSS 像素，截图为二倍图。完整样式和坐标见 [renderer 输出](php-common-renderer.log)。元素数组依次为首个类名、文字、x、y、宽、高、字号、行高、文字颜色和背景色。

- 抽屉右对齐，宽 900 或 675。头部高 55，背景浅色 #f4f8fd、深色 #282b3d。内容 y55 至 740。网格原点 (308,63) 或 (233,63)，宽 884 或 659，内缩 8，行列间距 16。
- 卡片宽 284 或 321.5，高 143。外框 1，头部高 69，勾选框 14×14，标题字号 16、行高 24。正文高 72，内边距 20，控件宽 242 或 279.5，高 32，字号 14。
- 底栏高 60，距左 20 的两个模式按钮各 42×30。两组操作 3 + 2，每项 52×32，组内重合 1，组距 12。无 .default 的 ini 恢复按钮禁用，FPM 无模式切换且恢复按钮可用。

## 两套语言环境的行为断言

- 首行 PHP 8.4.23，17 张卡片仅 log_errors、error_log、display_errors、memory_limit 初始启用。更改开关，关闭 display_errors，开启 cgi.fix_pathinfo，把带两侧空格的 240M 输入 memory_limit。输入后立即点保存，实测零次写入。等待原版 500ms 防抖更新 Monaco，草稿保留 240M，新增 PHP-CGI 节，移除 display_errors。文件尚未写入。
- 开启 curl.cainfo，取消选择后仍为带引号的默认路径。再次选择含空格的文件，原版 pathHandler 和写回分别加引号，实测产生两层引号。切回源码仍有编辑标记，点击保存才写入一次。文件对话框指定 openFile 和 showHiddenFiles。
- 回到常用设置后关闭，从 PHP-FPM 同一行打开 FPM 配置，只见源码。加载默认模板出现对应 84 的监听路径。关闭后重新打开 php.ini，仍为常用设置，memory_limit 为 240M。未再次调用 getIniPath。英文、中文两次加载共用同一隔离分区，首轮读取 ini 路径一次，第二轮命中缓存。每次挂载 ini 组件都会调用 initCACertPEM。
- 复查 7202666e、04e7f0a3、96a8f0bf。043533fa 的 scripts/frankenphp-php-ini-test.ts 检查共享配置组件的 typeFlag 与 IPC 隔离，885e2c2b 删除，本次只读该断言。Conf/drawer.vue 收到 version 却未传给 ConfSetup，源码存在保存后误选重启目标的风险。原版对照只记录现象，适配策略见 [PHC1–4](../../../../modules/php-common.md)。
