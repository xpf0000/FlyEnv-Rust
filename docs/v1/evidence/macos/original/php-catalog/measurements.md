# PHP / PHP-FPM 系统版本库原版对照

c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。开发基线 f928337。开发前实跑 python3 -B tests/parity/original-renderer/php-catalog-probe.py --screenshots-dir OUTPUT。真实 Vue 组件、控制器和事件，隔离的 IPC、表行、设置和剪贴板。两轮 PASS，未修改系统。窗口高度 800 点。

| 入口和动作 | 英文浅色 1200 | 中文深色 900 |
|---|---|---|
| PHP Homebrew | [列表](original-en-php-brew.png) · [冲突](original-en-php-brew-conflict.png) | [列表](original-zh-php-brew.png) · [冲突](original-zh-php-brew-conflict.png) |
| PHP MacPorts | [列表](original-en-php-port.png) · [命令](original-en-php-port-tooltip.png) | [列表](original-zh-php-port.png) · [命令](original-zh-php-port-tooltip.png) |
| PHP-FPM | [Homebrew](original-en-php-fpm-brew.png) · [MacPorts](original-en-php-fpm-port.png) · [Static](original-en-php-fpm-static.png) | [Homebrew](original-zh-php-fpm-brew.png) · [MacPorts](original-zh-php-fpm-port.png) · [Static](original-zh-php-fpm-static.png) |

表头列宽按上述顺序。Homebrew 为 156/150/170/406 与 138/150/170/359。MacPorts 为 442/200/120/120 与 377/200/120/120。已安装为绿色勾，未安装同名冲突为黄色提示并禁用安装。探针断言冲突行仍能复制命令，已安装行保留完整 tap，php56 安装命令六行。点官网得到 https://windows.php.net/download/ 。切换 FPM 后来源沿用 PHP，父页签单独记忆。两次探针均记录一次 port 读取、三次 brew 读取、五次仅含两条已安装全名的升级查询、一次 tap 请求和一次保存。tap 回调延后时基本列表已可用。
