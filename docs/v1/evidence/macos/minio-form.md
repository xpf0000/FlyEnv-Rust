# MinIO 常用配置增量

macOS arm64，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，新版基点 c17d4618。验证范围为本记录同批的 Minio/Common、Fields、Hints、Directives 和 Conf/CommonFields。原版 2174f3c6 加入 Config.vue，1ef3d3ee 修复关闭字段多留空行。沿用 Conf/index.vue → common.vue → commonItem.vue 的六组默认展开、复选框、下拉、证书目录及提示。按窗口宽度 1024/1280/1536 切换 2/3/4/5 列。沿用 NSH Accordion 的多选、焦点及减弱动态效果，已有非分组调用方沿用同一网格。

- config.form.source **PASSED**。Node 24.14.0 执行 `node tests/parity/minio-form.mjs` 退出 0。逐项从固定原版 git 对象比对 29 项顺序、分组、缺省值、引号策略、选项及中英文提示。此项仅属源码核对。
- config.form.edit 采用共享 DocumentController 草稿，按 fork 的首个等号、匹配外引号、最后有效赋值读取。仅更新对应赋值，关闭时移除全部活动同名项，保留注释和未知行。凭证占位不加引号，口令字段遮盖。原版 500 ms 后整表回写可能覆盖随后手改的原文，这里同步写草稿，仍由用户显式保存。选择目录复用 chooseConfigDirectory，取消、换文档或值已改变时不接纳迟到结果。
