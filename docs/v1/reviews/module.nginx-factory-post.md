# Nginx 初始化、站点和启动准备独立后审

post-nginx-independent，macOS arm64。原版 c39c72df，Rust 增量自 49dd081a。依据 module.nginx-pre.md 的 NG08、NG09，复核 NginxConf.ts、macOS 原包、fork/module/Nginx/index.ts 与正式启动链。

## 已签行为的回归

初版变更使旧版出厂副本在恢复后丢失站点引用。对 49dd081a 执行 git show，逐字节确认旧 nginx.conf 等于新 FACTORY 加五条临时路径且没有新增 user。旧副本不再等于新模板，原有 flyenv-sites.conf 又会阻止再次自动挂载。legacy-default-red 复现。修复后 restore_template 仅接受精确的新旧出厂文本且当前 http 直接挂载时才给草稿补引用。legacy-default-green 核实旧副本字节未动、手改副本原样返回、未挂载不补。default-final 和 default-legacy 的实窗覆盖改副本、取消、再恢复、保存、删除副本后重开。旧模板专属反例由 Rust 用例验证。

temp-other 的实际 nginx 运行覆盖 MIME、PHP 版本去重、现存文件与链接、启动和重启日志拒绝。perm-final-log 和 permission-final.png 可见下方 access.log 权限错误。右下提示截短，普通用户运行时 nginx 对 user 指令另有忽略警告。未改权限或备份日志。common-final 的九项状态和保存回归通过。仅更新 module.nginx-post.md 的 log-prepare、php、restore 摘要，python3 scripts/check-migration.py 通过。

## 新行为核查

- nginx.goal.template 与 nginx.goal.default-file。原版缺主文件时解包并替换路径再写相同副本。asset-final 比对新根主文件和副本，保留单 worker、1024 连接、哈希 512/128、200m、sendfile on、keepalive 120。普通用户不写原包的 user root owner，采用相对日志路径，站点按需挂载。temp-green 实际启动后 lsof 未发现监听。temp-check 验证重开保留手改主文件和独立副本。沿用已有初始化标记，已初始化后人为删除主文件不自动重建，区别于原版。
- nginx.goal.assets。核对十四个辅助文件含五个默认副本逐字节匹配原包。temp-check 的中断反例在 pathinfo.conf 外链处停止，主文件和默认副本均未发布，移除外链再试保留修改过的 fastcgi_params 与 mime.types。asset-final 的外链副本被拒且草稿未变。
- nginx.goal.temp。temp-red 在首装含临时路径的旧实现失败。temp-green 实测 run 外链遭拒且外部目录为空，删除链接后启动重建 run，补五项及 id -un 对应用户，副本不变。二次启动不改配置，单独检查不补缺项，再启动仅补缺失的 proxy 项。macOS 从已有 nix 0.32.0 读取有效用户，两份锁文件仅添加模块引用。按前审保护已有 user 和自定义值，混合换行、多 http、行内块等不猜改。root、无法解析或不符合安全字符集的账号跳过 user 插入，未实测此类账号。
- nginx.goal.sites。-p 指向 common，相对 logs/access.log 与权限拒绝路径一致。sites-first 和 sites-later 覆盖首站在首次启动前及启动后创建、受管站点实际响应、引用恢复保存后重启、手删引用、BOM 和同名链接保护。sites.rs 对自动升级核对原始字节和精确模板，包含首启补写与旧模板版本。保留既有站点管理边界，未导入外部任意虚拟主机目录。

## cb105b69 提交复核

核对 factory.md 与 config.json、files.json 的十条双向断言，认可上述五项在 macOS arm64 的限定行为与已列保护差异。另用 git show 取出 c39c72df 原包，SHA-256 为 9df62b03d18680ebf3f7a77c100f0a54b0225998157724d0be4d83bdc41b9ecd。解压后比较十四项辅助文件及经过上文路径、用户、挂载与 keepalive 空格适配的主模板，均匹配。独立计算 cb105b69 的十一份 macOS 输入文件摘要，均与 factory.md 和工作区一致。机器门禁仅跟踪源码，模板和辅助文件后续变化需重新逐字节核查。

PARITY module.nginx nginx.goal.assets post-nginx-independent APPROVED d5753c6b7011a10b6ec8d1fe2d4299d9f1ce209f7e3f097f857031880776d99e

PARITY module.nginx nginx.goal.default-file post-nginx-independent APPROVED db36552ab0b389dbc40b66fd4986c0e5e6349e14f3839699e3fe98d9921d0cb1

PARITY module.nginx nginx.goal.sites post-nginx-independent APPROVED 40f110a19835dfdbbedf301d8ec6b4370ce2814396573dbadc722aa75562f864

PARITY module.nginx nginx.goal.temp post-nginx-independent APPROVED 92d194495713b20bbb938dcd2f16a0925a5754345384ef28e7efa27d396ad725

PARITY module.nginx nginx.goal.template post-nginx-independent APPROVED a861f703229cae96cb4536bbabc4d0c8c510f89388b9ecc851c677cb0387414c

## 32d035eb 工厂配置增量

核对旧版 zip 的 common/conf/nginx.conf 与 nginx.conf.in 字节一致。d-assets 验 14 份辅助文件及拒绝外链，d-default 验缺默认副本禁用。主文件运行中丢失报告 missing，重新初始化才补写，单独修改的副本不覆盖。首次审查发现带 user root owner 首行的旧版默认副本无法继承已挂载站点，现按原版两个路径的原样替换结果精确匹配。dfinalunit 覆盖含空格的旧版文本、附加手改、保留挂载与副本字节。新生成的配置对含空格的路径加引号，移除 root worker 指令。dhost 通过证书及站点用例，d-legacy 真实加载旧 vhost 并产生双日志。

公共工具条变更与摘要复核见 [独立增量后审](file-tools-post.md)（/root/post）。
