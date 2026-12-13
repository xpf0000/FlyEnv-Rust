# PHP 扩展独立前审

php_ext_pre 从固定 c39c72d 独立提取行为、三份原版回归和[中英文实拍](../evidence/macos/original/php-extension/measurements.md)，复核[主清单](../modules/php-extension.md)后批准 PHE1、PHE2、PHE3、PHE6。PHE4 补入独立的 shivammathur/extensions tap 确认、重试和按 bin 缓存，PHE5 补入升级前无扩展库时不得复制、清理不复制和共享终端。再次独立复验 PHE4、PHE5 通过。测试只核实原版，Rust 验收另列。
