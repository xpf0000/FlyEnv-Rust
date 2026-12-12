# 自定义版本路径实测

macOS arm64，原版 c39c72d，原生基于 2035ccb 和 887f4f5。主窗按用户约定只测原版有效最小宽度及以上。隔离测试根，用户目录不写入。

~~~sh
python3 -B tests/ui/verify-directory-dialog.py --screenshots-dir OUTPUT
nsh test tests/ui/ServiceTable.test.tsx --target macos
python3 -B tests/ui/verify-service-table.py --screenshots-dir OUTPUT
python3 -B tests/ui/verify-node-installed.py --screenshots-dir OUTPUT
python3 -B tests/ui/verify-scan-directories.py --phar COMPOSER_287_PHAR
~~~

- [原版 23 个状态](original/custom-path/measurements.md)与[新版 15 个状态](custom-path/)使用同一组测试目录。1200 × 800 [英文空](custom-path/custom-path-nginx-empty.png)、[重复项](custom-path/custom-path-nginx-added.png)、[长路径](custom-path/custom-path-nginx-long.png)，900 × 800 [中文深色](custom-path/custom-path-composer-existing.png)、[替换](custom-path/custom-path-composer-replaced.png)。真实原生目录组件和模拟选择、读写，独立运行 10/10。包括首读失败、重试、同值、取消、关闭、保存部分失败、保存中卸载、重开等待和 500 宽对照。
- ServiceTable 3/3，检查安装行、目录、PATH 首命中与目录成员信息。Env 使用图标，按无障碍说明验两种来源，详情仍核对完整文本。未识别行按原版悬停后核实错误，不能启动。
- 正常 App.tsx 用两份同版 Nginx 和一份失败程序，验证选择、备注、取消、重开、移除登记，三个文件仍在。Node 22.23.3 与 22.14.0 实测重复进入、损坏偏好、重试、移除失败行、详情。正常 Nginx 偏好损坏后打开目录，恢复有目录无选择的文件再重试，仍停在 Service。Redis 8.6.0 和 Composer 2.8.7 各登记同一目录两次。每移除一行，关闭前已验证磁盘偏好，第一次关窗仍可见程序，第二次关窗重扫后程序行消失且文件仍在。初版夹具误在未初始化的非空目录预写偏好，被既有归属保护拒绝。现用产品初始化后只在窗口关闭时预写临时登记。
- 使用临时数据模拟已登记目录，未通过新版签名包操作真实 NSOpenPanel。已更新 verify-packaged-nginx.py 的取消、选择、替换和关闭脚本，面板、隐藏目录和新建能力另验。未改文件选择或文件打开授权边界。
