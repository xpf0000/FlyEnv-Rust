# postgresql.pgadmin-companion · 正常服务窗口

macOS 15.0.1 arm64、NSH 0.8.1、Homebrew PostgreSQL 17.10。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。使用 App.tsx 的 AppKit 开发宿主、独立 FLYENV_POC_HOME 和临时回环端口。此探针会用系统默认浏览器打开本机 pgAdmin。

```sh
python3 -Bu tests/ui/verify-postgresql-panel.py --pg-ctl /opt/homebrew/opt/postgresql@17/bin/pg_ctl --screenshots-dir "$(mktemp -d)"
```

先前在 d5928595 的单独源码副本中，宿主编译通过，首个 nsh test --attach 等待并发构建超过 100 秒，退出 1，未执行产品操作。改用主工作区冻结宿主，共享现有构建缓存。私有离线轮包、并发、登记与取消的既有覆盖见[后端证据](../postgresql-pgadmin.md)。

## 前置失败与修正

- 6aefda203f30c8dbcab9d50486330fcc33371b0a，宿主 SHA-256 `36f6e4de3eb8994506f2e3a7f1e98e283c5c700723de64b3bb778e83efbf3110`。Homebrew Python 3.12 的 libexec/bin 软链在 PATH 时，点击后[私有 venv 建立失败](venv-failure.png)，退出 1。隔离复现 `/usr/bin/python3 -I -m venv --copies --without-pip "$dir/venv"` 返回 `This build of python cannot create venvs without using symlinks`，Homebrew 3.12.12 成功。
- 同一 SHA 在探针隔离 PATH 另加 3.12 的真实父目录，完成[联网首装](installing.png)和[打开](running.png)。8 段 NSH 步骤通过。lsof 见面板 PID 25159 监听 127.0.0.1:5050，Chrome 标签清单见 2026-12-21 06:27:05 UTC 的 pgAdmin 4，地址 http://127.0.0.1:5050/browser/ 。SQLite 登记为回环 62020 的 root。单停后 SQL 返回 42，数据库停机释放 62020。总脚本因附加的静态资源访问日志断言退出 1，宿主同时记录两次 App.tsx 重建，不能作为冻结通过。改用 lsof 绑定 PID 与浏览器标签实际地址，拒绝重建，截图先落在仓库外。

## 冻结结果

Git 0e144daa2409609f4870b69326b8c45925e52daf，AppKit 1200×800 英文浅色，宿主 SHA-256 `653d429c4139a6b74f78011552af14691fa856096eec3b6b55470b4a5c6a45a9`。原失败 PATH 只加 Homebrew 软链目录和 PostgreSQL bin，产品修订后选中 MacPorts 3.13.3，实测命令退出 0，reject_log 未发现热重建。[步骤日志](final/steps.txt)

- PG-ADMIN-INSTALL PASSED。服务页初始化、启动 17.10，点击 pgAdmin 4，打开按钮在[常驻安装提示](final/installing.png)期间禁用，产品联网在私有 venv 安装 pgAdmin 9.17。实际 PostgreSQL 根、注册文件和 Python 环境随临时目录清理。
- PG-ADMIN-BROWSER PASSED。[运行窗口](final/running.png)恢复按钮并保留停止入口。SQLite 中 FlyEnv PostgreSQL 为 127.0.0.1:62499 的 root。lsof 绑定面板 PID 29446，端口 5050。按脚本提示在 30 秒内独立用 Chrome 标签清单核对，新增标签 914809082 于 06:33:06 UTC 打开，标题 pgAdmin 4、URL http://127.0.0.1:5050/browser/，与前次 06:27:05 的旧标签 914808973 区分。未检查第三方浏览器内部操作。
- PG-ADMIN-STOP PASSED。点击单停后进程消失，真实 Unix socket 查询 SELECT 42 返回 42。随后停止数据库，pgAdmin 入口消失，62499 端口关闭。
