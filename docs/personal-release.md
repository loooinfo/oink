# 自用发行

本复刻通过 `.github/workflows/fork-release.yml` 为 `v*` 标签构建 Windows x64 未签名 MSI。工作流仅允许在 `loooinfo/oink` 执行，先运行前端检查、路由/协议/输入及快捷动作服务端测试，再使用上游包装脚本构建、验证 MSI 内容及构建来源。

也可以从默认分支手动运行工作流，在 `tag` 输入中指定已存在的版本标签。两个原生检查任务都检出该标签，安装包与源码始终绑定标签提交。

发行版本取最新上游正式版与上一自用版中的较高者，加 `0.0.1`，同步 Cargo、npm、Tauri 与 `packaging/identity.json`。更新双语 CHANGELOG 及 `.github/update-notes.json`，提交代码后推送版本标签。工作流把安装包、匹配源码、`BUILD_INFO.json`、`release-windows.json` 和 `SHA256SUMS` 发布为预发行版。

个人发布包关闭 `packaging/update-trust.json` 中两种平台的上游自动更新开关，保留原有校验机制。应用下载按钮和 README 指向本复刻。不要把个人发行改动混入快捷动作的上游功能 PR。

`BUILD_INFO.json` 记录复刻提交、上游比较基准、产品源码树哈希、构建编号、签名状态、自动更新关闭状态和发行附件校验。发行源码用同一提交的 `git archive` 生成，包含完整许可证及原作者署名。安装包的 MSI 内容验证沿用上游脚本。

本次没有 macOS Developer ID/公证材料，因此不提供 macOS 安装包。可在原生 macOS 环境运行功能测试，不把交叉编译结果当成多机实测。
