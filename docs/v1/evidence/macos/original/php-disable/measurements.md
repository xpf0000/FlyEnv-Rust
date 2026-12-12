# PHP 禁用函数原版

固定 c39c72d。运行 python3 -B tests/parity/original-renderer/php-disable-probe.py --screenshots-dir OUTPUT。原版 Vue、Element Plus、localForage 在隔离配置下运行，文件读写和 IPC 用内存数据。两套均 PASS。原版每组 7 张图按 original-{en,zh}-php-disable 命名，后缀为 search、invalid、edit、delete、ini 和 fpm。

- [英文浅色 1200×800](original-en-php-disable.png) 和 [中文深色 900×800](original-zh-php-disable.png)。75% 右侧抽屉，标题高 55，背景点击可关闭。内侧边距 12，搜索 200×32。表头 y157 高 49.2，首行 y206.2 高 51.2。列宽 342/342/150 或 230/229/150。两个图标各 20，间距 12。
- 169 项默认候选和外部 hidden_fixture 合计 170 行。原版两端包含查询、候选外项编辑删除无操作、选中项置顶、新增空值和重复名称、非法首字符、改名和删除确认均检查。错误框 420×193 或 420×169，删除确认 420×104。
- [嵌套 ini](original-en-php-disable-ini.png) 读取保存前值，返回保留勾选，保存一次，FPM 重开显示三勾，无重启。对原始 IniParse.set 另做内存实验，发现其他段与相似键被误写，原 CRLF 统一变为 LF。处置见 [PHI4](../../../../modules/php-ini-rows.md)。
