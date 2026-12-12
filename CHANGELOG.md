# Changelog

Personal fork release notes, newest first, in English and Simplified Chinese. Upstream: [oinkvm/oink](https://github.com/oinkvm/oink). This is a modified personal build, not an official upstream release.

## 0.3.8

### English

- **[Added]** Shortcut actions by scope: Show Desktop, Lock Screen, and custom Windows/macOS chords. Target the pointer's device, all available devices, or selected devices, with optional local inclusion. Presets default to off.
- **[Added]** Execute once after releasing the trigger, without changing pointer focus. Optional capability negotiation skips older devices; Boot/input-instance checks and duplicate filtering reject stale requests.
- **[Revised]** Protect recording from enabled actions, preserve unsaved edits across unrelated settings snapshots, retain existing Tab/Escape recorder behavior, and reclaim discarded native permits.
- **[Revised]** Save target lists and new custom rules without duplicate entries; identify custom action rules by stable IDs so identical chords remain separate and edits/removal retain the correct fields.
- **[Revised]** Avoid releasing/restoring another owner's held keys. Busy target keyboards skip custom chords; Windows Show Desktop explicitly minimizes windows instead of toggling Win+D.
- **[Revised]** Disable upstream automatic updates in personal source and release builds; download future installers manually from this fork.
- **[Added]** Windows x64 test release with native checks, matching source, SHA-256 checksums, and build provenance. The MSI is unsigned; macOS installers are not included. Real multi-device desktop/lock behavior still needs user testing.
- Upstream base: `3e663a654b328193cef072972d4f26e32846cd09` (stable 0.3.7). Version increased by `0.0.1` to 0.3.8.

### 简体中文

- **[新增]** 支持按作用范围执行快捷动作：显示桌面、锁定屏幕和分别配置 Windows/macOS 的自定义组合键。范围包括指针所在设备、全部可用设备及指定设备，可选择包含本机；预设默认关闭。
- **[新增]** 触发键全部松开后执行一次，保持指针焦点；独立能力协商跳过旧版本设备，Boot/输入实例校验和重复过滤阻止过期请求。
- **[修订]** 录制时阻止已启用动作误触发，无关设置刷新保留未保存草稿，保留原录制器 Tab/Escape 取消行为，并回收已丢弃原生请求的许可。
- **[修订]** 保存目标设备集合及新增自定义规则不再重复追加，按稳定 ID 识别自定义规则，多个相同执行键的规则不会混合，修改及删除保留正确字段。
- **[修订]** 不再释放/恢复其他输入来源按住的键；目标键盘忙时跳过自定义组合键。Windows 显示桌面改为明确最小化窗口，避免 Win+D 切换恢复窗口。
- **[修订]** 自用源码及发布包关闭上游自动更新，未来从本复刻手动下载安装包升级。
- **[新增]** Windows x64 测试发行流程，包含原生检查、匹配源码、SHA-256 校验和构建来源信息。MSI 未签名，本次不含 macOS 安装包；多机桌面/锁屏实际效果仍需用户测试。
- 上游基准：`3e663a654b328193cef072972d4f26e32846cd09`（正式版 0.3.7），版本递增 `0.0.1` 为 0.3.8。
