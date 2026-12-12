# macOS Etcd 版本来源

原版 c39c72d 的[前审 E1–E7](../../reviews/etcd-sources-pre.md)。平台 macOS arm64。所有安装、配置与数据使用临时私有根。Static 只使用官方预编译包。

## 实际后端

运行 `cargo test --locked -p flyenv-etcd`、`cargo test --locked -p flyenv-application --test etcd_sources`、模块 Clippy 与 ohmyrust audit。常规用例通过。单独运行以下真实用例。

- `cargo test --locked -p flyenv-etcd --test static_packages official_zip_install_scan_uninstall_reopen_and_retry -- --ignored --nocapture`。实际接口返回 3.7.4、3.6.17、3.5.36。初次 180 秒超时，另一次重复下载时网络中断。将损坏 ZIP 放入首次请求前，验证坏缓存失效、重新下载、解压、扫描、删除和重开后的缓存命中，321.32 秒通过。3.7.4 共 22883675 字节，SHA256 8288e23b0c531af38b4daa72d4c3a83886ff773b0950d9b38e1174b0370cb36a。重开复用归档，重新核对发布方摘要，归档传输 0 字节。因此首次离线重开无法承诺安装。
- `FLYENV_TEST_ETCD_ZIP=<官方 ZIP> cargo test --locked -p flyenv-etcd --test static_packages cached_zip_must_match_publisher_and_active_member_cannot_be_removed -- --ignored --nocapture`。真实 PID 83107 监听时拒绝删除，停止后删除安装，成员数据库保留。运行中的服务须先由用户停止，这与原版自动停止存在差异，待后审。

## 原生普通窗口

`python3 tests/ui/verify-etcd-sources.py --archive <etcd-3.7.4.zip> --screenshots-dir <临时目录>`，退出 0。真实获取[版本目录](etcd/etcd-versions-catalog.png)，再将已验证 ZIP 放到独立缓存，[安装和扫描](etcd/etcd-versions-installed.png)后查验三个程序和服务器版本。选中版本，[查看删除选项](etcd/etcd-versions-manual.png)，[大小写错误](etcd/etcd-versions-wrong-phrase.png)时禁止提交，取消后文件仍在。选择 Homebrew 再跨页返回，保持选择且无 MacPorts。重开后读取两条私有备注，[精确确认](etcd/etcd-versions-confirmed.png)再检查文件、选择和备注。无关备注、配置与 ZIP 字节不变。

目录缓存按模块和体系结构复用非空数据一小时，刷新重新读取本地状态。界面任务由模块 StaticController 持有，切页保留，退出时释放，删除后分别更新安装列表、备注与来源。原版同状态截图、Homebrew 行操作、取消时序、丢失 bin、失败恢复与后审仍在跟踪。
