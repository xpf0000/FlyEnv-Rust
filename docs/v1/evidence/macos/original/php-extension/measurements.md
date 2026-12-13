# macOS 原版 PHP 扩展

基线为 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。原始 ui-reference 仅有 Nginx 对照图，故从两个 PHP 服务表的行菜单进入原版 PHP/Extends.vue，复拍 Loaded、Homebrew、Macports 和嵌套 Config.vue。用隔离 Electron 渲染原版 Vue、Element Plus、Monaco 和原版样式。PHP、文件、包管理器、升级元数据与剪贴板使用内存适配。未安装或删除系统包，未触发服务操作。

```sh
python3 -B tests/parity/original-renderer/php-extension-probe.py --screenshots-dir OUTPUT
```

| 视图 | 英文浅色 1200×800 | 中文深色 900×800 |
|---|---|---|
| 无 php-config | [Loaded](original-en-php-extension-static.png) | [已加载](original-zh-php-extension-static.png) |
| 搜索 Zend | [结果](original-en-php-extension-static-search.png) | [结果](original-zh-php-extension-static-search.png) |
| 刷新失败保留 16 项 | [告警](original-en-php-extension-static-error.png) | [告警](original-zh-php-extension-static-error.png) |
| 嵌套 php.ini | [配置](original-en-php-extension-static-ini.png) | [配置](original-zh-php-extension-static-ini.png) |
| Homebrew | [三列](original-en-php-extension-brew.png) | [三列](original-zh-php-extension-brew.png) |
| Macports | [三列](original-en-php-extension-port.png) | [三列](original-zh-php-extension-port.png) |

- 原版抽屉宽 80%，起点 x240 / 180，标题高 55，右侧按钮各 46×32，离右边 20。无 php-config 时文件夹禁用呈红色，不影响查询。嵌套 ini 宽 75%，绑定所点行。
- 卡片 x252 / 192，y67，宽 936 / 696，高 721。卡头 57，切换组 y85 高 22，刷新图标 24。表头 y125，字号 14，首行 y178.2，常规行高 53.2。名称单元格额外左缩进 24。状态图标居中 18×18，色值 #01cc74。失败告警使表头下移 52。
- Loaded 两列均分 467 / 347。Homebrew 操作列固定 190，其他两列各 372 / 252。Macports 固定 150，其余各 392 / 272。名称表头中的搜索框高 26，宽 188，距标签 20，可随容器收缩，中文深色 Homebrew 实测宽 179.44。Homebrew 示例中 redis 同时显示更新、清理旧版、复制和删除，操作换行使英文行高 113.59，中文行高 81.39。
- 原版 Loaded 搜索去空白、忽略大小写、单向包含，curl-wide 不命中 curl。初次读取、失败刷新、成功重试共 3 次，进入同一行 FPM 菜单重开不增加请求。非包管理器安装有 php-config 时会显示 Default 空白页。
- 两个来源按目录中实际 .so 判断状态，redis 与 xdebug 排在前三个未安装项前。XDEBUG-wide 能查到 xdebug，复制指令为 zend_extension=xdebug.so，模板含 FlyEnv-xdebug-ini-begin。原版读取扩展和包管理器安装状态分离。

在固定原版目录用 node_modules/.bin/tsx 分别执行 scripts/php-loaded-extensions-test.ts、scripts/homebrew-extension-package-test.ts、scripts/homebrew-upgrade-controller-test.ts 均通过。覆盖指定 CLI 和 ini、Zend 与普通扩展合并、过期结果丢弃、并发刷新、实际扩展入口委托、确认路径的原子复制、互斥和部分成功。测试使用受控依赖，不能据此判断本机包变更通过。
