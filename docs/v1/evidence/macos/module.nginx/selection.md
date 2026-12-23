# Nginx 路径、选版与备注 · macOS arm64

原版 Module.ts 126–206、ServiceManager/index.vue。Nginx 模块和安装控制器仍以验证过的 bin 操作，不将偏好文件用作执行授权。以下测试均用独立临时根，命令与结果按断言沿用。

- 31724d8a 初步修复普通发现的回退写入，见[实测](../module.nginx.md)。后审核实三字段不足以在应用关闭期间判断换版。python3 -B tests/ui/verify-nginx-selection.py 初次模拟关闭时替换旧路径未改选。新增选版身份字段后通过。继续增加仍位居首行的同路径替换，四次实窗全部成功。临时脚本仅实现 -v。9.10.0 与 9.9.0 按数值排序，变为 9.8.0 后首选 9.9.0，另一路径升级至 9.11.0，重开保留 9.9.0，偏好 mtime 不变。关闭期间已选项降至 9.7.0，重开写入另一项的 bin、安装目录和版本，再换为 9.12.0，路径不变而身份更新。
- node --experimental-transform-types tests/architecture/nginx-selection.mjs 以正式 Store 和 InstalledController 配合受控返回值，验证空、失败、过期和并发偏好写入。历史三字段没有原版本，沿用 bin 直到下次选择。没有原版依据在仅查看有效选择时写文件。
- c72ce3a0。python3 -B tests/ui/verify-nginx-notes.py 初次宿主宽度与驱动预期不同，显式设 1200×800。postToPid 未进入编辑，改为先确认已授权的前台测试宿主和坐标，再发出系统 1、2 连击。单击未进入，双击编辑，输入“切换焦点”后点击选择按钮触发失焦，磁盘精确匹配。加 --path 后只验证 Finder。初次 AXDocument 不可用，改以本次临时目录生成唯一名称，Finder 窗口标题命中，关闭命中的窗口。未据此宣称读取到 Finder 完整路径。
- python3 -B tests/ui/verify-service-table.py --screenshots-dir OUTPUT 使用两份实际同版程序，铅笔编辑，回车提交、Esc 放弃，重开保持独立，移除目录仍保留程序。界面沿用[宽窗](service-table-wide.png)及[窄窗](service-table-narrow.png)。

PARITY module.nginx nginx.goal.selection nginx.goal.selection.forward a6faa02d1dda59503d3b73068a3d1bea908d9c76 冷启动后有效选择未重写，退出期间已选项从 9.9.0 降为 9.7.0，重开改选 9.11.0。

PARITY module.nginx nginx.goal.selection nginx.goal.selection.reverse a6faa02d1dda59503d3b73068a3d1bea908d9c76 同路径仍为首项时也更新至 9.12.0，空表、失败、过期及并发改选未覆盖已有偏好。

PARITY module.nginx nginx.goal.notes nginx.goal.notes.forward a6faa02d1dda59503d3b73068a3d1bea908d9c76 临时安装目录名与 Finder 窗口标题相同。单击未编辑，双击输入后失焦写入切换焦点。

PARITY module.nginx nginx.goal.notes nginx.goal.notes.reverse a6faa02d1dda59503d3b73068a3d1bea908d9c76 同版不同路径的第一份回车提交 first installation，第二份 Esc 放弃 abandoned，重开后仅保留第一份备注。
