# Host → Apache 命名站点独立后审

行为项 `hosts.apache-sites`，审查人 visual。原版 `c39c72d`，产品 `5fafd83`，macOS arm64。正常静态、双 FPM、按域 TLS 与运行中重新应用均通过。该版本删除站点时遗留两份 Apache 私有日志，删除回收未通过。[业务前审](apache-host-sites-pre.md)

## 正常入口与运行边界

- 固定原版的 Host 登记及 Apache 生成器在独立临时根实际执行。历史 `26f18f30`（#700）将 vhost 和日志标识稳定在 site.id。两份同名不同端口的登记生成不同文件，HTTPS 站同时生成 HTTP 和 HTTPS vhost。PHP 84 使用原版 Unix socket 模板，静态站替换掉 FastCGI handler。改名并改到共用根后，原版保留已有 vhost 自定义行。
- 正式 AppContext 用 Homebrew Apache 2.4.66、Nginx 1.27.5、PHP-FPM 8.3.32 与 8.4.23，既有 Host 两组实机测试 2/2。两个域名共用目录与每引擎的监听，SNI 用各站的测试 CA 确认，跨站 CA 校验失败。只停一个 FPM 时对应 PHP 请求分别得到 Nginx 502、Apache 503，另一站的 PHP 和静态文件仍可访问。端口预占及证书私钥不匹配均保留旧 Apache PID 和可用 TLS。同路径替换证书后新 CA 有效，旧 CA 失效。
- 正常 AppKit 两次从私有根建站、改名、增加别名、取消删除和确认删除。最终批次 Nginx 端口 58870、58871，TLS 58872；Apache 共享 HTTP 58874，TLS 58875。删除第一站后另一站仍提供共同目录中的原始文件；窗口退出后两引擎释放监听。curl 只走回环及临时信任证书。
- Apache 保管运行配置，先验证证书公钥配对、语法及新增监听，再更新既有实例；快照中的私钥 mode 为 0600。生成的站点关闭 .htaccess，由 PHP owner 提供当前受管 socket。手工修改单份 Apache vhost 后保留自定义指令是原版已验证行为，当前原生窗口只提供登记字段。系统 DNS、信任库、低端口、反向代理、非 macOS 安装及中途断电尚未实测。

## 1200 × 800 点的同状态画面

原版加载固定的 Host/Index、ListTable、Edit 和项目自身主题，在隔离 Electron 中用应用实存的登记替代系统桥。左侧预留原壳宽度。正常 AppKit 与原版均使用英文浅色。编辑图刻意停在保存前：背后仍是 first.test；正在编辑的域名为 renamed.test，别名为 alias.test。列表图则使用保存后的真实登记。

| 状态 | 原版 Electron | 正常 AppKit |
| --- | --- | --- |
| 两站共用文档根，Apache 与 Nginx 已启动 | [原版列表](../evidence/macos/apache-host-parity/original-apache-host-sites.png) | [原生列表](../evidence/macos/apache-host-parity/apache-host-sites.png) |
| 第一站编辑中的 rename 和两套端口 | [抽屉顶部](../evidence/macos/apache-host-parity/original-apache-host-edit.png) · [原版 Apache 端口](../evidence/macos/apache-host-parity/original-apache-host-ports.png) | [原生抽屉](../evidence/macos/apache-host-parity/apache-host-edit.png) |

原版表内链接按运行引擎显示 URL，PHP、备注和菜单另列；原生列出文档根和每个引擎的协议端口，四个端口的行在此宽度将 Remove 换到下一行。两端使用右侧抽屉。原版把 PHP 和端口分组，多引擎设置位于 Advanced；原生直接显示可选 Apache 端口和证书路径。原版编辑器内同时检查了真实根、别名与两个 Apache 端口。

## 删除回归

原版 Host/index.ts 先调用 delNginxVhost，再调用 Apache/Host.ts 的 delVhost。独立夹具实写两个 ID 各自的 access/error 日志后删除改名的第一站，两份目标日志都消失，另一站的两份内容原样。原版还尝试清理旧域名路径并忽略个别失败。

在 `5fafd83` 的真实 Apache/FPM 工作流给 removeSite 增加同一断言，登记返回成功，剩余站点的实际 PHP 请求继续响应，但已移除 ID 的 access_log 和 error_log 均仍在：实测存在状态为 `[true, true]`，期望 `[false, false]`。原生 Nginx 的 include 回滚只处理刚写入的配置文件。此处的失败定位在 Apache 站点日志回收。

## 复验

复用 [实机二进制环境与命令](../evidence/macos/apache-host-sites.md)，运行 cargo test 的 host_sites 目标。取得原版同数据画面：

```sh
original=/absolute/path/to/FlyEnv
out=$(mktemp -d)
python3 tests/ui/verify-host-sites.py --nginx /opt/homebrew/bin/nginx --httpd /opt/homebrew/bin/httpd --openssl /opt/homebrew/bin/openssl --screenshots-dir "$out/native" --original-fixture "$out/rows.json"
python3 tests/parity/verify-original-renderer.py --views apache-hosts --original-checkout "$original" --apache-host-fixture "$out/rows.json" --screenshots-dir "$out/original"
"$original/node_modules/.bin/tsx" --tsconfig "$original/tsconfig.json" tests/parity/verify-original-host-sites.mjs "$original" /opt/homebrew/bin/nginx /opt/homebrew/bin/openssl
```
