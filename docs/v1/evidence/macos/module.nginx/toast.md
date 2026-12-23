# Nginx 清空日志的公共提示

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust d10b40da02b77cf6f0b300ce55638fc28f9cd727 → a478082fa23af000bc1dcc1d8462e929a1dad203。macOS arm64，1200 × 800。

用户截图为右下角 Log cleared。独立前审从 Log/setup.ts 的 MessageSuccess(base.success) 和 MessageError 追到 util/Element.ts。Rust 之前用 logCleared 进入普通通知，clear 失败也走右下角。新增测试在修复前等待顶部 message-error 超时。Nginx 两个日志页现共同采用公共成功和错误层。只在清空写入成功、组件仍挂载时触发成功回调，取消无提示。Nginx 日志页的读取、定位和清空异常都保留分类与原因。其他 LogView 调用者沿用原提示。

- python3 -B tests/ui/verify-nginx-log-errors.py OUTPUT.png 通过。[顶部成功提示](toast.png)仅出现一条，自动关闭。只读失败检查唯一顶部错误及 Permission denied、正文与 inode 不变。
- python3 -B tests/ui/verify-log-files.py --screenshots-dir OUTPUT 通过。最初第二次确认后立即点击切页被顶部提示遮挡，等待超时。改为关闭提示后切页，两个文件分别核对。发行面板脚本同步更正断言，本次未重新打包。
- nsh check、python3 scripts/check-architecture.py 通过。

PARITY module.nginx nginx.goal.clear-log nginx.goal.clear-log.forward a478082fa23af000bc1dcc1d8462e929a1dad203 两份日志确认清空都只出现一个顶部 Success，关闭后可切换页签，另一份日志内容保留。

PARITY module.nginx nginx.goal.clear-log nginx.goal.clear-log.reverse a478082fa23af000bc1dcc1d8462e929a1dad203 取消清空无成功或错误提示，只读文件清空失败时顶部仅报一次权限错误，原文件不变。
