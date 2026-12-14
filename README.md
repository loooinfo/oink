<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/banner-dark.png">
    <img alt="Oink — Oink Is Not only a KVM. Your computers, working as one." src=".github/assets/banner-light.png" width="860">
  </picture>
</p>

# Oink — Personal fork

**English** | [简体中文](README.zh-CN.md) | [日本語](README.ja.md) | [한국어](README.ko.md)

Oink, short for "Oink Is Not only a KVM", is modern software that builds a peer-to-peer sharing network across multiple Windows and Mac computers. Use the keyboard, mouse and trackpad of any device to control any nearby device, with the same native feel everywhere; play the audio of several devices through the speakers or headphones connected to one of them; share the clipboard and drag and drop between devices; discover devices on the local network automatically; all traffic is encrypted by default.

## About this fork

This is a **modified personal fork** of [oinkvm/oink](https://github.com/oinkvm/oink), maintained by [loooinfo](https://github.com/loooinfo). It is not an official upstream release. Original Oink attribution and licenses are retained.

Comparison base: [`3e663a6`](https://github.com/oinkvm/oink/commit/3e663a654b328193cef072972d4f26e32846cd09), upstream stable **0.3.7**. Personal test release: **0.3.8**. Differences reviewed on 2026-12-14.

- **[Added]** [Shared shortcuts](docs/scoped-shortcuts.md): up to five fully customizable, named mappings with separate trigger and Windows/macOS execution keys. Target the pointer's device, all available devices, or selected devices, with optional local inclusion. The sole default is an editable, removable Show Desktop example (Win+D); it starts disabled.
- **[Revised]** Fix recording admission, draft preservation, permit reclamation, and keyboard-state side effects; see the [audit report](docs/scoped-shortcuts-audit.md).
- **[Fixed in 0.3.8]** Declare shortcut capabilities in the actual connection profile so remote devices execute shared actions. Upgrade every participating device and reconnect.
- **[Added in 0.3.8]** Accept shared shortcut actions from other devices, enabled by default and saved on each device. A dedicated Shared Shortcuts settings section uses collapsible mapping cards and the existing light/dark theme.
- **[Revised]** Disable upstream automatic updates in personal source builds and release packages. Download links point to this fork; upgrades are manual.
- **[Added]** Windows x64 test releases with a bilingual [CHANGELOG](CHANGELOG.md), matching source, SHA-256 checksums, and `BUILD_INFO.json`.

The personal version is the upstream stable version plus **0.0.1**. Further fixes keep this version and increase the build number; this revision is **0.3.8 / build 308003** (tag `v0.3.8-r3`). This release provides an unsigned Windows x64 MSI. macOS functionality is retained, but no macOS installer is provided in this release. Devices need a supporting version to participate in shortcut actions; older versions can still share input and skip these actions.

## Install

Get installers and matching source from [GitHub Releases](https://github.com/loooinfo/oink/releases).

Download `Oink-0.3.8-windows-x64.msi`, quit Oink, and run the installer on each participating Windows device. Configure and enable mappings under Settings → Shared Shortcuts and follow the [manual test steps](docs/scoped-shortcuts.md#实机验证). Download future updates from this fork. The source ZIP matches the installer commit; use `SHA256SUMS` and `BUILD_INFO.json` to check provenance.

Supported operating systems and versions:

- **Mac:** Apple silicon (arm64), macOS 14.2+; Intel (x64), macOS 14.2+ (untested)
- **Windows:** x64, Windows 10 version 1809 (build 17763) or later, or Windows 11. Windows 10 versions before 22H2 are untested. Windows 10 LTSC (such as LTSC 2019 / LTSC 2021) does not include the WebView2 Runtime; install the Microsoft Edge WebView2 Runtime (Evergreen) first: https://developer.microsoft.com/microsoft-edge/webview2/

If SmartScreen says "Windows protected your PC", use **More info → Run anyway** only if offered. UAC may show an unknown publisher.

### Sponsor

The following sponsorship link belongs to the upstream author. If this project helps you, consider supporting their AI subscription costs. Those tokens help make Oink better.

<a href="https://ko-fi.com/hachiwii"><img alt="Ko-fi" src="https://ko-fi.com/img/githubbutton_sm.svg" height="36"></a>

## Contributing

This project does not accept pull requests without context, because there is no one to review the code. Please use [Issues](https://github.com/oinkvm/oink/issues) for all bug reports and feature requests. When you report a problem, please include your device environment, diagnostic data, steps to reproduce and your AI-assisted investigation's conclusions. Using Oink in real environments and sending feedback is the biggest contribution to this project.

## FAQ

**Is Oink based on, or compatible with, Deskflow?**\
No. Oink is a project started completely from scratch. It uses its own peer-to-peer (not client–server) protocol and is not compatible with other software KVMs.

**Do I have to designate one device as the controller?**\
No. Oink uses a peer-to-peer design: the keyboard and mouse connected to any device can control the other devices.

**Can I share trackpad gestures?**\
Yes, but trackpads on Windows have not been tested.

**Does it support clipboard sharing and drag and drop across operating systems?**\
Yes. The clipboard is synced across devices automatically, and you can drag text, images and files directly from one device to another — even straight into apps such as Chrome.

**Do I need to buy a license for personal or commercial use?**\
No. Oink is free software released under GPL-3.0-only with additional terms, so you can use it for any personal or commercial purpose without asking for any further license. If you distribute Oink or a modified version of it, you must provide the complete source code under the same license, keep the original author attribution and license notices, and mark your changes; under the additional terms you also may not use the Oink name to promote derived products. Modifying Oink only for your own use, without distributing it, carries none of these obligations.

## License

This project is licensed under [GPL-3.0-only](LICENSE) with [additional terms](LICENSE-ADDITIONAL-TERMS.md).
