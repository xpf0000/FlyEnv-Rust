# ftp-srv · macOS arm64

2026-12-16。原版 c39c72d，参见 [FTP 迁移范围](../../modules/ftp.md)、[前审](../../reviews/ftp-pre.md)、[后审](../../reviews/ftp-post.md) 和 [原版 Vue](original/ftp/README.md)。

| 状态 | 1200 × 800 英文浅色 | 900 × 800 中文深色 |
| --- | --- | --- |
| 账户 | [列表](ftp-srv/en-accounts.png) | [列表](ftp-srv/zh-accounts.png) |
| 新增 | [生成密码](ftp-srv/en-add.png) | [生成密码](ftp-srv/zh-add.png) |
| 重名、缺目录 | [校验](ftp-srv/en-duplicate.png) | [校验](ftp-srv/zh-duplicate.png) |
| 编辑 | [改密前](ftp-srv/en-edit.png) | [改密前](ftp-srv/zh-edit.png) |
| 删除 | [空表](ftp-srv/en-empty.png) | [空表](ftp-srv/zh-empty.png) |

- `python3 -B tests/ui/verify-ftp-srv.py --screenshots-dir OUTPUT`。从正常侧栏进入，使用临时 HOME 与合成数据，新增密码 16 位，重名不写文件，改密后保持顺序和目录，仅所有者可读。重开核对密码，取消删除不变，再删除至空表，两个目录保留。
- `cargo test --offline --locked -p flyenv-ftp-srv --lib` 7 项通过。真实回环临时端口上传下载、失效账户拒绝匿名登录、撤销所有同名会话并释放被动监听、超时拒绝重启、模块重启与退出释放、修订号冲突、异常文件和额外字段。Clippy 按模块、tsc、架构运行及负例、桥接自检通过。桥接匹配 63 个类型与 346 个模块方法。
- 未在默认 21 端口或非回环地址开服。未使用真实账户，也未实测目录选择、Finder、跨客户端互通。运行地址和切换 IP 的原生同态图待补。
