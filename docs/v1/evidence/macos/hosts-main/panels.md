# H01–H03、H08 · 站点原生桌面验收

2026-12-27 在 macOS 15.0.1 arm64 运行 d09f23ff 的正式 App.tsx，保留起点的加载态。开发宿主每项使用单独的临时数据目录和窗口，按子进程 PID、可执行文件名和临时目录限制面板驱动。Finder 另核对具体选中项。测试文件为生成的站点、路径和证书选择样例，没有导入系统信任。截图记录应用状态，系统表单的结果由 AppKit 辅助功能、文件内容、目录与登记交叉验证。以下结果不依赖运行其他模块的发行验收。

| ID | 实际操作及结果 |
| --- | --- |
| PANEL01 | [编辑器](panel-paths.png)中依次选择项目目录、public.crt、private.key。三项分别取消两次，控件恢复且原值不变。确认后逐项核对完整路径。放弃编辑后登记字节和所选文件不变。 |
| PANEL02 | [打开原版备份](panel-import.png)前取消两次，无登记，备份文件不变。选择后下一次打开保留原目录。第一次[预览](panel-preview.png)后放弃，无 host.json。再次选中并[确认](panel-confirmed.png)产生两条登记和私有映射。未绑定此临时根的 Helper 同步失败仅出现一条网络提示，没有 Web 应用重试。退出重开 [800 × 640](panel-reopened.png)，两条记录、备注、原定时任务引用不变，源文件保持原样。 |
| PANEL03 | 从[站点导出](panel-export.png)两次取消无文件，确认写入 hosts-custom.json 和 restore.test.nginx.conf，核对 ID 51 的登记、备份版本和内嵌与独立 Nginx 配置。下一次保存定位 Host-Export，取消后两文件不变。导出后的提示曾遮住再次打开菜单的按钮，等提示关闭后仅复测导出与下一目录，以及先前未执行的 PANEL04。 |
| PANEL04 | 在 Tomcat 分组从真实打开面板导入上述两条 Web 登记，随后直接保存 [after-import.test](panel-tomcat-import.png)，无需刷新。三条记录并存，前两条和原备份不变。 |
| PANEL05 | Finder 依次选中 app.hosts.txt、站点根目录 web 和私有 managed/rewrite/101.conf。前两项不重写登记、预览或其时间戳。最后一项在显式打开时才建立空文件。早期驱动递归查找超时，又把分栏视图的当前目录当成父目录。改为只在目标窗口核对实际选中项，三项均通过。 |
| PANEL06 | 从[Web](panel-web-qr.png)下载 shop.test:18080.png，从 [Tomcat](panel-tomcat-qr.png) 下载 drawer.test:56982.png。分别两次取消无文件，再保存，Finder 均选中目标，下一次仍定位 QR-Export。PNG 各为 300 × 300，通过 Vision 解码得到含端口的完整 HTTP URL。取消下一次保存，内容及原登记不变。 |
| PANEL07 | 真实双击备注后在行内换焦点不保存。[Web 重名](panel-web-duplicate.png)和 [Tomcat 跨分组重名](panel-tomcat-duplicate.png)均回滚，登记和修改时间不变。第二次编辑 Web 名称、备注并在搜索框输入 s，[只保存 ID 101](panel-web-quick.png)。Tomcat 失败时未打开 DNS 设置。 |
| PANEL08 | [打开](panel-tomcat-opening.png) Tomcat 抽屉输入未保存内容。对准下层启动组坐标点遮罩，取消关闭后表单保留。确认放弃后[仍在当前分组](panel-tomcat-closing.png)，重新打开、关闭，登记不变。 |

PANEL06 的重复合成悬停在原生焦点切换时丢失。一次真实悬停已完成取消和保存，但 Finder 置前后无法复焦。改用受控子窗口的真实鼠标移动和 AXPress，并将临时目录在 Swift 和 Python 之间统一为解析后的同一位置。只复测两条二维码路径。PANEL07 和 PANEL08 初版在项目菜单悬停未稳定前点击，改为等分组项显示后选取。以上修订限于验证驱动。

## 复现

需要解锁的桌面及辅助功能授权。按顺序执行，前台操作期间不切换焦点。TOMCAT 指向已有的 Apache Tomcat 10.1.63 解压目录。旧仓库须在固定提交 c39c72df，src 无未提交差异。

```sh
D=$(mktemp -d)
export JAVA_HOME="$(/usr/libexec/java_home)"
python3 -B tests/ui/verify-legacy-site-import.py --original ../FlyEnv --distribution "$TOMCAT" --screenshots-dir "$D/backup"
for op in paths finder quick qr-panel
do
  python3 -B tests/ui/verify-site-operations.py "$op" --screenshots-dir "$D/$op"
done
for op in quick overlay qr-panel
do
  python3 -B tests/ui/verify-tomcat-sites.py --distribution "$TOMCAT" --screenshots-dir "$D/tomcat-$op" "--$op"
done
```

[主界面对照](README.md) · [网络实测](network.md) · [记录和联动](workflows.md)
