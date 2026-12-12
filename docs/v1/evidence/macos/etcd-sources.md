# macOS Etcd 版本来源

原版 c39c72d 的[前审 E1–E7](../../reviews/etcd-sources-pre.md)。平台 macOS arm64。所有安装、配置与数据使用临时私有根。Static 只使用官方预编译包。

## 实际后端

运行 `cargo test --locked -p flyenv-etcd`、`cargo test --locked -p flyenv-application --test etcd_sources`、模块 Clippy 与 ohmyrust audit。常规用例通过。单独运行以下真实用例。

- `cargo test --locked -p flyenv-etcd --test static_packages official_zip_install_scan_uninstall_reopen_and_retry -- --ignored --nocapture`。实际接口返回 3.7.4、3.6.17、3.5.36。初次 180 秒超时，另一次重复下载时网络中断。将损坏 ZIP 放入首次请求前，验证坏缓存失效、重新下载、解压、扫描、删除和重开后的缓存命中，321.32 秒通过。3.7.4 共 22883675 字节，SHA256 8288e23b0c531af38b4daa72d4c3a83886ff773b0950d9b38e1174b0370cb36a。重开复用归档，重新核对发布方摘要，归档传输 0 字节。因此首次离线重开无法承诺安装。
- `FLYENV_TEST_ETCD_ZIP=<官方 ZIP> cargo test --locked -p flyenv-etcd --test static_packages cached_zip_must_match_publisher_and_active_member_cannot_be_removed -- --ignored --nocapture`。真实 PID 83107 监听时拒绝删除，停止后删除安装，成员数据库保留。后端拒绝直接删除运行中的版本。正常界面确认后先按 bin 停止对应服务，成功再删除，该交互实测见下。

## 原生普通窗口

`python3 tests/ui/verify-etcd-sources.py --archive <etcd-3.7.4.zip> --screenshots-dir <临时目录>`，退出 0。真实获取[版本目录](etcd/etcd-versions-catalog.png)，再将已验证 ZIP 放到独立缓存，[安装和扫描](etcd/etcd-versions-installed.png)后查验三个程序和服务器版本。选中版本，[查看删除选项](etcd/etcd-versions-manual.png)，[大小写错误](etcd/etcd-versions-wrong-phrase.png)时禁止提交，取消后文件仍在。选择 Homebrew 再跨页返回，保持选择且无 MacPorts。重开后读取两条私有备注，[精确确认](etcd/etcd-versions-confirmed.png)再检查文件、选择和备注。无关备注、配置与 ZIP 字节不变。

目录缓存按模块和体系结构复用非空数据一小时，刷新重新读取本地状态。界面任务由模块 StaticController 持有，切页保留，退出时释放，删除后分别更新安装列表、备注与来源。原版同状态截图、Homebrew 行操作、取消时序、丢失 bin、失败恢复与后审仍在跟踪。

[独立视觉对照](../../reviews/etcd-sources-visual.md)核对两层确认、警告、按钮与取消行为，记录修正前的实际差异。

修订后再次运行同一脚本，两个新窗口均退出 0。实拍覆盖两个独立对话框、第二层红色 OK、准确警告、右上关闭、禁用状态与标题。错误大小写按 Enter 没有提交，多余空格仍不可确认，正确输入取消后回第一层，再打开输入已清空。重开后使用两个临时端口实际启动受管版本，etcdctl put /delete retain 返回 OK。确认删除后两端口均不再监听，安装目录清除，profiles 下成员数据库保留。图片链接已更新为本轮结果，修订前图片可在 ddf4374 检出。

## 后审返修与系统复测

[独立后审](../../reviews/etcd-sources-post.md)提出的身份、缺失程序、清理失败、选择及缓存已逐项复测。目录返回的 removalIdentity 绑定根与目录的设备号及 inode、收据与可执行文件指纹。普通窗口进入删除时再次核对，Rust 在同一个服务操作中先校验身份再按 bin 停止，移除前重新核验。换包后刷新也无法复用原确认。缺少 bin 后刷新只显示 Install。原目录移走后清理失败时警告给出残留位置，独立刷新，不重放。目录缓存文件名区分 macOS 体系结构，空表重入重读。

- `cargo test --locked -p flyenv-etcd` 14 项常规通过。覆盖更换根目录、有效替换安装重新查询、不可清理的子目录、缺 bin 和目录权限失败。真实 cached_zip 用例再次运行，3.7.4 PID 15630 在替换收据及重新查询后均保留，旧确认不能停止或删除。随后正常停止、卸载和成员数据库保留通过。
- `python3 tests/ui/verify-etcd-sources.py --archive <etcd-3.7.4.zip> --other-bin <3.6.14/etcd> --screenshots-dir <私有目录>` 五次普通窗口启动通过两轮实测。删除当前版本后回退到 3.6.14。重开第二次安装并删除非当前 3.7.4，保留 3.6.14 文件、选中项和备注。Node 24 调度回归覆盖最后一个版本、迟到扫描、后到用户选择、读写失败及重试。NSH StaticController 覆盖空列表重入与不可变确认。
- `python3 tests/ui/verify-server-package-rows.py --mode controlled --modules etcd nginx redis postgresql --etcd <3.6.14/etcd> --screenshots-dir <私有目录>` 退出 0。使用真实窗口和私有程序。原先使用 headless 剪贴板断言未能读到实际系统剪贴板，改为读取 macOS pbpaste 后命令精确匹配。etcd 仅 Homebrew，其他三模块均两种管理器，取消确认不提交，随后各行安装、卸载和刷新均成功。未写系统包。代理设置、升级、旧版本清理与 MCP 消费者单列。
