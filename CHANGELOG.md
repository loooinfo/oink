# Changelog

Personal fork release notes, newest first, in English and Simplified Chinese. Upstream: [oinkvm/oink](https://github.com/oinkvm/oink). This is a modified personal build, not an official upstream release.

## 0.3.8 — 原生录制修复构建 4 / Native recording revision 4 (2026-12-14)

### English

- **[Fixed]** Capture shared shortcut triggers and execution chords in the native input owner, before system shortcuts, existing Oink hotkeys or forwarding can consume them. Win+D, Alt+Tab and existing bindings can now be recorded.
- **[Audit fixes]** Retain ownership of swallowed keys until release; handle backend-attested lost releases, preserve keys pressed before admission and mask Alt/Win menu activation. Ignore the macOS Fn helper when recording function keys. Reject unavailable capture and expired admission, cancel abandoned acknowledgements, and keep cancellation token-bound.
- **[Revised]** Rebuild the bilingual README around the personal-fork style used by loooinfo/finallyshell, retaining upstream attribution and license notices.
- **[Dependency fix]** Update the development dependency `ws` from 8.22.0 to 8.23.2 to address GHSA-37g9-w4hg-h9qr.
- Version stays **0.3.8**, build **308004**, tag `v0.3.8-r4`. Upgrade directly with the Windows x64 MSI; manual updates remain enabled as the only update path.

### 简体中文

- **[修复]** 共享快捷键的触发键与设备组执行键改由原生输入线程捕获，在系统快捷键、普通 Oink 快捷键和转发前拦截，修复已有快捷键执行后无法录入的问题，覆盖 Win+D、Alt+Tab 等。
- **[审计修复]** 录制结束后保留吞键的松键归属；处理原生后端确认的丢失松键，保留开始录制前已按下的键，并屏蔽 Alt/Win 的菜单激活；macOS Fn 辅助键不提前结束功能键录制。拒绝不可用捕获和过期启动，清理丢失确认的录制，取消仅作用于同一 token。
- **[修订]** README 参考 loooinfo/finallyshell 的自用复刻风格，使用居中图标、双语说明、功能分区与下载导航，保留上游署名和许可证。
- **[依赖修复]** 开发依赖 `ws` 由 8.22.0 更新至 8.23.2，修复 GHSA-37g9-w4hg-h9qr。
- 版本保持 **0.3.8**，构建 **308004**，标签 `v0.3.8-r4`；Windows x64 MSI 直接覆盖升级，继续从本仓库手动下载更新。

## 0.3.8 — 自定义映射构建 3 / Custom mappings revision 3 (2026-12-14)

### English

- **[Revised]** All shared shortcut actions are customizable named mappings, up to five groups. Edit, remove, enable and configure trigger/execution keys and target scope for every mapping. Keep one disabled, editable Show Desktop example; Windows Win+D toggles back to the previous windows on the next trigger.
- **[Revised]** Move Shared Shortcuts into its own settings section, with themed receiving controls, collapsible numbered cards, trigger-to-execution panels and save/undo actions.
- **[Compatibility]** Convert saved Show Desktop and Lock Screen presets to editable Windows/macOS chords while retaining names, triggers and targets. Preserve configurations above the new limit until the user reduces them. Win+L execution uses the native Windows lock API.
- Version stays **0.3.8**, build **308003**, tag `v0.3.8-r3`. Build dependencies, logs and staging stay under `/tmp`; native multi-device execution still needs manual testing.

### 简体中文

- **[修订]** 全部共享快捷动作改为可命名的自定义映射，最多 5 组；每组均可编辑、删除、启用，并设置触发键、执行键和作用范围。默认只保留一个关闭的、可编辑的“显示桌面”示例；Windows 执行 Win+D，下一次触发恢复窗口。
- **[修订]** “共享快捷键”使用独立设置章节，接收开关、编号折叠卡片、触发到执行的双栏配置和保存/撤销栏均适配原有主题。
- **[兼容]** 旧显示桌面、锁屏规则转换为可编辑的 Windows/macOS 组合键，保留组名、触发与目标；超过 5 组的旧配置保留，待用户自行减少。执行 Win+L 使用 Windows 原生锁屏 API。
- 版本保持 **0.3.8**，构建 **308003**，标签 `v0.3.8-r3`。依赖、日志和打包暂存仅在 `/tmp`；多机实际效果仍需用户测试。

## 0.3.8 — 修复构建 2 / Revision 2 (2026-12-14)

### English

- **[Fixed]** Shared shortcut actions only executed locally in 0.3.8 because the actual connection profile omitted their optional capability. Declare that capability so supported peers receive and execute actions. Upgrade every participating device and reconnect.
- **[Added]** “Accept shared shortcut actions from other devices”, enabled by default and saved immediately on this device. Disabling it rejects remote actions and revokes queued remote requests; local actions and outgoing requests remain available. The choice survives restart.
- **[Revised]** Separate action headings and enable switches from trigger/scope fields with a dedicated card header, theme backgrounds, and visible borders.
- **[Revised]** Preserve unsaved shortcut rules when changing receiving permission; report failed permission saves for retry. Add routing, application-profile, API, persistence, and settings regressions.
- Windows x64 unsigned MSI, matching source, and checksums. Version remains 0.3.8; build increases from 308001 to 308002; upstream automatic updates remain disabled. Test multi-device desktop/lock behavior on real machines.

### 简体中文

- **[修复]** 0.3.8 快捷动作仅在本机执行：实际连接能力列表遗漏快捷动作能力。补齐声明，使支持功能的其他设备接收并执行动作。所有参与设备都需升级并重新连接。
- **[新增]** “接受其他设备共享快捷动作”开关，默认开启，修改后立即在本机保存。关闭时拒绝远端动作并撤销排队中的远端请求；本机动作和向其他设备发送动作仍可使用，重启保留开关状态。
- **[修订]** 动作名称和启用开关使用独立卡片标题栏，通过主题背景和边框与触发键、作用范围等配置区分层级。
- **[修订]** 修改接收开关保留未保存规则，保存失败显示错误并可重试；补充路由、应用能力、API、重启保留和设置页回归。
- 提供 Windows x64 未签名 MSI、匹配源码和校验值。版本保持 0.3.8，构建号从 308001 升至 308002，上游自动更新仍关闭；多机桌面和锁屏实际效果需实机测试。

## 0.3.8 — 初始构建 / Initial build (2026-12-12)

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
