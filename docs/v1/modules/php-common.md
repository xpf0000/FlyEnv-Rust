# PHP 配置与常用设置

固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。先对照 [1200 英文](../evidence/macos/original/php-service/original-en-php-ini-common.png) 和 [900 中文](../evidence/macos/original/php-service/original-zh-php-ini-common.png)，再查 PHP/{Config,FpmConfig}.vue、Conf/{drawer,common,commonItem}.vue、Conf/setup.ts、IniParse.ts、fork/module/Php/index.ts。7202666e 引入按段新增与删除，04e7f0a3 按 typeFlag 隔离缓存。当前 scripts 下未找到此配置表专测。

| ID | 验收 |
|---|---|
| PHC1 | PHP、PHP-FPM 及禁用函数内 php.ini 使用所点行，75% 右抽屉、55 点头、60 点底栏，头部左侧整体可关闭。源码与常用选项在 php 持久化。FPM 配置只显示源码，允许点背景关闭。php.ini 禁点背景关闭。底部二组按钮为打开、保存、恢复默认，导入、导出，600ms 提示。保存只重启原运行代次。沿用按路径隔离的监管模板和私有默认文件能力，原版在 Mac 无 .default 时禁用 ini 默认值，Rust 有内置模板。 |
| PHC2 | 按序 log_errors、error_log、display_errors、short_open_tag、file_uploads、cgi.fix_pathinfo、max_execution_time、max_input_time、memory_limit、post_max_size、upload_max_filesize、max_file_uploads、default_socket_timeout、error_reporting、date.timezone、curl.cainfo、openssl.cafile。四组 Off/On 默认 On，cgi 0/1 默认 1。文本缺省按序为 300、60、128M、20M、20M、20、60、E_ALL & ~E_NOTICE、PRC。仅存在才勾选，未启用禁输入。2/3/4/5 列，8 点边距，16 点间距，中英文提示。 |
| PHC3 | 三个可输入的文件字段使用原生单文件选择。error_log 默认空，另两项默认私有 CA/cacert.pem。原版从 static/tmpl/macOS/cacert.pem 首次复制，已有不覆盖。保留单次引号，取消不变，过期回调不得写回其他行。不把选择路径用作读删文件授权。 |
| PHC4 | 常用设置与源码同一草稿，保存、切换、导入和默认值相互同步。保留即时编辑，避免原版 500ms 内保存未捕获输入。目标段为 PHP、PHP-CGI、curl、openssl，兼容全局和已有实际配置节。精确匹配有效键。保留非目标键、注释、CRLF、特殊字符与关闭后重开草稿。避免原版多余引号、相似键和批量改写。按版本验证磁盘与运行值，拒绝并发覆盖。 |

96a8f0bf 及当前 getIniPath 按 version.bin SHA256 前 16 位隔离，禁止直接编辑系统 /etc、/private/etc 和 /opt/local。复核 043533fa:scripts/frankenphp-php-ini-test.ts 的 typeFlag 与 IPC 隔离断言，该脚本在 885e2c2b 删除。列数按整个窗口宽度 1024/1280/1536 分界。原版选文件使用 openFile、showHiddenFiles 和当前值，空返回不变。
