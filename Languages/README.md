# Pawly 语言文件

以 [en.json](en.json) 为模板，填写语言名称、代码和作者，翻译 `texts` 下的文字。保留键名和 `{reason}` 等占位符。使用 UTF-8 保存，文件名与语言代码一致，例如 `de.json`。可在 Pawly 设置中添加本地语言文件进行预览。

在仓库根目录运行 `python Languages/check.py`，检查重复键、空值和占位符。新增内置语言时，还需更新 [语言载入列表](../rust/desktop/src/config.rs) 和 [桌面界面译文](../rust/desktop/assets/ui.json)，确保译文顺序与载入顺序一致。

简体中文翻译基于 [ed20000](https://github.com/ed20000) 的贡献。各语言文件保留了对应作者信息。
