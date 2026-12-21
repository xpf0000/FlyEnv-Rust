# MariaDB AppKit

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。运行 `python3 -B tests/parity/original-renderer/mariadb-manage.py`。首次动态 import 被旧夹具别名截获，抽屉等待超时。移除临时 Vite 中该别名后退出 0。实际 Vue MariaDB/Index、ServiceManager、Mysql/Manage 和 addDatabase，隔离 Electron 1200×800 英文浅色，服务和空 SQL 表由只读夹具提供。原版只对照右侧内容，留白区域不代表原侧栏。

[服务](original-mariadb-service.png) · [抽屉](original-mariadb-manage.png) · [建库](original-mariadb-add.png)

使用 `export PATH="$HOME/.cargo/bin:$PATH" CARGO_TARGET_DIR="$PWD/target"`，每场景运行 `python3 -B tests/ui/verify-mysql.py /tmp/maria-ui-proof/场景 --mariadb /opt/homebrew/opt/mariadb/bin/mariadbd --scenario 场景`，11.8.8 场景改用 mariadb@11.8。隔离 HOME、FLYENV_POC_HOME、私有测试端口，原生 App.tsx 开发宿主，检测到 rebuilt 即失败。macOS arm64，当前工作区带既有主题改动。

- 6ff8c94b，packages，56869，12.3.2，退出 0。中文浅色 [Homebrew](packages/brew.png) 可用版本排序、已装识别，[MacPorts](packages/port.png) 输出 11.4～10.5 与本地索引过期提醒。未执行真实包更改。
- 6ff8c94b，toast，56889，11.8.8，PASSED。占用临时端口，[抽屉](toast/failed-start.png) 和 [服务页](toast/service-error.png) 各单条顶层消息，分别手关和自动消失，按钮恢复无 PID。抽屉旧停服提示误写 MySQL，另验修订。
- 6ff8c94b，management，56673，经过建库及导出后检测到 rebuilt App.tsx，退出 1，丢弃窗口证据。下轮转仓外截图，冻结后补测。

## 修订后冻结

d712da1d0d05abea328713f0654d379d588f4487，target/debug/nsh-app-flyenv-native-macos-host 的 SHA-256 为 fcc078ab7bacbde13a68100f656766dd295f6938f4b14a99d00383c3d6a5405f。management 56968 和 reset 57025 虽走通第一窗操作，日志分别含 4 和 8 次 rebuilt，舍弃。这期间仓外截图、生产 TSX 文件 mtime 未变，但同一 target 有并行编译。停止并行编译后只复测受影响场景，保留拒绝重载断言。

- install，57074，12.3.2，退出 0。[临时 brew](install/install.png) 仅模拟同一目录的写入与退出码，真实内嵌终端装卸合成公式 mariadb@8.91、离页[重挂](install/reattached.png)、完成刷新、[退出 17](install/failed.png) 和取消。检查完整排序和三次安装命令，验证期间[运行兄弟版本](install/parallel.png) 的真实服务器 PID 不变，最后停服。没有改动系统软件。
- management，57156、57252，12.3.2，退出 0。附加 `--php "$HOME/Library/PhpWebStudy/app/static-php-8.4.23/sbin/php-fpm"`。正式侧栏进入，两个版本顺序、刷新、[常用默认值](management/defaults.png)、[端口和带空格 socket](management/common.png)、真实 SQL 查询 @@socket、[phpMyAdmin 提示后取消](management/site-confirm.png) 无发布目录。[管理](management/manage.png)→[建库](management/add.png) 后核对实际 utf8mb4_uca1400_ai_ci 及记录文件无组和其他权限。截图密码是未使用的临时随机值，建库前重新生成。中文粘贴备注、回车、勾选、目录、[备份](management/backup.png) 只生成一个含 sampledb 的 SQL。关停重开，[停服文案](management/stopped-drawer.png) 指向 MariaDB，再启动读回备注，关闭后 PID 和 socket 消失。
- 对照原版及[原生服务](management/service.png)，同为 1200×800、英文浅色，12.3.2 运行且选中，11.8.8 停止。五页、工具、行菜单、管理按钮顺序、空表、表单顺序与默认选项一致。新版保留运行 socket，真实环境列有 PATH 勾选，原版只读夹具没有。原生控件字体、焦点、必填星号和确认文案存在差异。未验真实输入法候选窗。
- reset，57265，11.8.8，退出 0。[中文深色窄窗](reset/narrow.png) 800×700，提示和确认问题均含 MariaDB，确认问题含 root。取消不写记录，仅更新本地口令时 PID 不变并显示重试，[确认重置后](reset/recovery.png) PID 改变，查询恢复，无重试按钮。最后停服、无遗留 socket。
- family，57293、57347，退出 0。`python3 -B tests/ui/verify-mysql-family.py --mariadb /opt/homebrew/opt/mariadb/bin/mariadbd /opt/homebrew/opt/mariadb@11.8/bin/mariadbd --screenshots-dir /tmp/maria-ui-proof/family`。首次 57103 旧探针等待已移除的 log-tools 按钮失败。根据 Log/index.tsx 和 LogReader.test.tsx 改用 ⌘F 与 log-tools-close。临时目录在退出时已清理，重建两个 profile 以验证日志、重开和切换。
  - 12.3.2 端口 57291，[mariadbd 配置](family/mariadb-12.3-config.png) 运行修改触发换 PID 后实查 max_connections=66。11.8.8 端口 57292，[mysqld 兼容配置](family/mariadb-11.8-config.png)，[另选版本](family/mariadb-11.8-other-selection.png) 后服务按钮和 socket 仍跟随运行实例。两者均用实际 SQL 校验版本、目录、端口、socket、错误口令、持久行，检索 ready for connections 与唯一 SELECT 标记，见 [11.8 错误](family/mariadb-11.8-error-log.png)、[慢日志](family/mariadb-11.8-slow-log.png)、[12.3 错误](family/mariadb-12.3-error-log.png)、[慢日志](family/mariadb-12.3-slow-log.png)。停止回收 PID 17812、18064 和端口。重开后占用新端口保持原选择、原 PID 18521 与原表，释放端口后[直接切换](family/mariadb-direct-switch.png) 到 PID 18607，另一目录数据正确，最后停止。
- site，57368，12.3.2，退出 0。同 management 附加 PHP 8.4.23。取消后重开、[真实下载](site/download.png)、检查 phpMyAdmin/index.php、host.json 中 phpmyadmin.test 与 config.inc.php 的 socket 模板，用 PHP mysqli 加载该配置并实查 @@port 等于测试端口。修改配置追加注释后[重新打开](site/site-preserve.png)，报保留配置且原始字节不变。停止实例再次运行 PHP 显示 stopped。未修改 hosts、未用浏览器登录。
