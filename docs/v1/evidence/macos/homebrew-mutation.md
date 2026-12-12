# 普通 Homebrew 操作与运行服务

macOS arm64。原版 c39c72d 的[前审](../../reviews/homebrew-mutation-pre.md)包含历史测试与 14 组实际准入调用。本次检查普通公式变更，命令执行者仍是管理器。

`FLYENV_BREW_TEST_ETCD=<3.6.14/etcd> cargo test --locked -p flyenv-application --test homebrew_admission -- --ignored --nocapture`。复制真实发行版至临时 Cellar 和同级 Cellar-copy，独立配置、数据与两条回环监听。只让具备 isolated-test 标记的私有程序记录包请求，未修改系统软件。

原先 PID 82735 运行时错误放行 Nginx 包操作，已关闭该测试会话和服务。修正后 PID 83356 复跑通过。清空构建缓存再跑，PID 90651 下 terminal.catalogOpen 和 terminal.open（具名与无模块两种请求）都被拒，install 和 uninstall 次数均为 0，原 PID 保持。手动停止后控制夹具等待，重复请求返回原 PTY，start、startVersion、restart 和 restartSaved 全被阻止。Cellar-copy 可启动并停止。释放夹具后终端退出 0，原路径可再启动，应用关闭回收。

已运行 `cargo test --locked -p flyenv-core package_manager`、application 的 server_package_rows、mongodb_packages、package_catalog 和对应 Clippy，常规检查通过。忽略的系统用例不计。架构 runtime、自测、wire、迁移检查通过。真实系统包变更、异常回收、并发时序、前端实拍与后审仍须逐项核实。
