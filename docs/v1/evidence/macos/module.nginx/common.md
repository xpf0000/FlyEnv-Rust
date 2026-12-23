# nginx.goal.common · macOS arm64

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 的 Nginx/Config.vue 第 185 行按最后一次编辑延时 500 ms。Conf/setup.ts 第 166 行保存时直接读取编辑器。独立前审核实短时间内可能读到上次草稿。起点 def1b833c7ae00cd2cd6a108125ec22c2a5e0468 已有[常用字段要求](../../../modules/conf-common.md)和即时同步保护。保留这项差异，未改变公共组件。仅手动保存写盘。

- 8fa449d520f2bad5ad055eae7415020858534a42。python3 -B tests/ui/verify-nginx-common.py。隔离 App.tsx 1200×800 实窗三段通过。首次误读 gzip 外层 enabled，改读 role:combobox[gzip]。九个 checkbox 和各字段初始可用状态一致，四项启用值为 120、200m、128、512。gzip 启用、选 on、禁用、再启用后仍 on。清空 keepalive_timeout 时禁保存，输入 144 后直接切源码，保存前磁盘未动，保存后全文只改变这两项。
- node tests/architecture/nginx-common.mjs，Node 24.14.0，退出 0。验证九项、嵌套、引号、注释、空值、重复与复杂配置，禁止注入额外指令。原版布局、语言和窗口参考沿用常用字段记录，不用此次交互替代目标级视觉验收。

PARITY module.nginx nginx.goal.common nginx.goal.common.forward 8fa449d520f2bad5ad055eae7415020858534a42 九项启用状态通过，gzip 恢复 on，切源码可见 144 和 gzip on，保存后全文相符。

PARITY module.nginx nginx.goal.common nginx.goal.common.reverse 8fa449d520f2bad5ad055eae7415020858534a42 空值禁保存，切源码前后磁盘未变，嵌套、重复及复杂指令不会被卡片改写。
