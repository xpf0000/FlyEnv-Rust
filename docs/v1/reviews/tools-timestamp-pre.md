# 原版 Unix 时间戳工具调查

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。范围为 `tools.unix-timestamp`，待独立前审。工具从 `Timestamp/Module.ts` 注册在 Converter 分类。`Index.vue` 显示当前 Unix 秒，提供时间戳转本地日期和日期转时间戳两组操作，各有独立的秒/毫秒选择。日期选择器按 `value-format="x"` 向组件提供毫秒字符串。双击当前秒将数字复制到剪贴板。历史 `94291e9d` 修复工具区域不能滚动的问题，窗口对照应覆盖窄窗与完整两组操作可达。

```sh
LANG=en_US.UTF-8 TZ=UTC node tests/parity/verify-original-timestamp.cjs ../FlyEnv
LANG=en_US.UTF-8 TZ=America/New_York node tests/parity/verify-original-timestamp.cjs ../FlyEnv
```

两次退出 0。夹具用原版 Vue 编译器与响应式运行时挂载实际 `Index.vue` 的 `setup`，在两时区核对同一瞬间、Unix 零点、秒和毫秒。原版对当前秒使用四舍五入，日期转秒使用向下取整，负 1 毫秒得到负 1 秒。`parseInt` 接受数字前缀随后跟单位；非数字结果留空，超出日期范围原版显示 `Invalid Date`。受控计时器验证挂载时刷新、每秒更新与卸载时清除。剪贴板由夹具记录，覆盖被传入的字符与反馈键。

正式接入须从工具目录和收藏进入，保留两组独立单位、本地时区和离页停止刷新，覆盖零点、负数、DST、非法输入及复制。宽窄窗口和各平台原生日期输入、系统剪贴板仍须实测；是否收紧非完整数字及日期越界文案须经独立前审核对。
