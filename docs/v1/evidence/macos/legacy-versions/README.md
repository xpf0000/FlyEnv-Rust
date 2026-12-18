# macOS arm64 旧版软件版本偏好

固定原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。原版 Electron 39.8.10 通过 `ConfigManager` 写入隔离的 `user.json`，原版 `InstalledVersionNote` 的 localForage 存储分别写入两份 Nginx 的备注。两份安装是本机 arm64 Nginx 1.27.5 的独立可执行文件副本，位于不同目录。

```sh
python3 -B tests/parity/version-notes/run.py --native-nginx /opt/homebrew/bin/nginx
python3 -B tests/parity/version-notes/run.py
cargo test --locked -p flyenv-application --lib version_migration
node --experimental-transform-types tests/ui/verify-version-preference-selection.mjs
nsh test tests/ui/Directory.test.tsx --target macos
```

生产 `AppContext` 验证预览取消、再次预览并确认、精确选中第二份同版本安装、两条备注、普通版本列表重扫和重开。Nginx 在导入前后均为停止状态，两个旧资料目录的指纹保持一致。另行验证备注导出的正常、缺失、过期和损坏四种实际 Electron 存储，输出权限为 0600。见[真实原版备份运行日志](round-trip.log)。

七项定向 Rust 回归覆盖确认、原文件被替换、已存备注保留、旧快照保存被拒、Java 8 格式及包装器、两个目录软链接换目标场景和目录写入失败。共享服务表的迟到扫描复现验证磁盘上的新选择及扫描目录。扫描目录界面 11 项回归通过，包含导入前已经打开的目录对话框重读和再次提交。

Apple Apache 2.4.59 和 Homebrew Apache 2.4.66 用实际 `apachectl -v` 生成旧版三元组，经产品桥接导入选择和备注，重开后保留已验证的 `httpd` 路径。Homebrew 包装器通过可变的 `opt` 链接引用 `httpd`，恢复时实际声明必须解析到扫描中的同安装行。MacPorts 的相邻包装器分支和自定义安装的其他脚本布局仍待验证。由变量或多重声明决定目标时，界面保留目录并提示重新选择安装。

```sh
cargo test --locked -p flyenv-application --lib apache_original_wrapper_round_trip -- --ignored --nocapture
FLYENV_APACHE_WRAPPER=/opt/homebrew/bin/apachectl cargo test --locked -p flyenv-application --lib apache_original_wrapper_round_trip -- --ignored --nocapture
```

早期锁屏尝试中系统前台为 `com.apple.loginwindow`，Open 面板助手返回 18。解锁后从完整开发宿主通过四次实际 AppKit Open、分别选择 `user.json` 与备注、取消预览、重开预览、确认及重启应用。取消保留了两份备份、两份二进制和全部目标偏好。确认后选中第二个私有安装，两份扫描目录和备注均落盘，服务一直停止。[AppKit 验收日志](window.log)

`legacy_versions_visual_live` 独立复核九张 WindowServer 截图。1200×800 与 800×640 的预览均完整显示可信路径说明、两份目录、软件版本和精确可执行路径。800×640 结果完整显示两份目录及备注计数。重开后的表格在侧栏展开时缩略显示路径，测试同时断言实际选中行与完整备注。该次未记录系统选择器本身的截图，也未覆盖无法恢复的警告行。

```sh
python3 -B tests/ui/verify-legacy-versions.py --nginx /opt/homebrew/bin/nginx --screenshots-dir /private/tmp/flyenv-legacy-versions-window
```
