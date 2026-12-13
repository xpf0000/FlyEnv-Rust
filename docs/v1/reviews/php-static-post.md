# PHP 预编译来源后审

独立 reviewer php_static_post 对照固定原版 c39c72d、[行为清单](../modules/php-static.md)与测试复核 PHS1、PHS2、PHS3、PHS4、PHS5。批准后端和正常路径。详见[真实下载与私有窗口](../evidence/macos/php-versions.md)。

- PHS1、PHS5 的两次连续文件系统读取失败曾在第二次丢掉已安装标记。补红测后将上次展示状态与当前删除凭据分离，探测不确定时不授予删除权。
- PHS3、PHS4 的受管 CLI 在扫描后被替换时，进入文档路径可能沿用过期身份。现于使用前重验已发布包，外部同版本路径不继承权限。两个问题均已独立复验。
- PHS2 的测试覆盖正常跨页安装、取消删除、确认删除。未验所有异常状态截图及 Intel Mac。扩展页另审。
