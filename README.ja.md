<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/banner-ja-dark.png">
    <img alt="Oink — Oink Is Not only a KVM。あなたのパソコンを、ひとつに。" src=".github/assets/banner-ja-light.png" width="860">
  </picture>
</p>

# Oink — Oink Is Not only a KVM

[English](README.md) | [简体中文](README.zh-CN.md) | **日本語** | [한국어](README.ko.md)

Oink は「Oink Is Not only a KVM」の略で、複数の Windows と Mac のあいだにピアツーピアの共有ネットワークを構築するモダンなソフトウェアです。どのデバイスのキーボード・マウス・トラックパッドでも近くの任意のデバイスを操作でき、どこでも統一されたネイティブな操作感を保ちます。複数のデバイスの音声を 1 台のデバイスにつないだスピーカーやヘッドホンで再生でき、クリップボードの共有とデバイス間のドラッグ＆ドロップ、ローカルネットワーク上のデバイスの自動検出に対応し、通信はデフォルトで暗号化されます。

## 個人用フォーク

これは [oinkvm/oink](https://github.com/oinkvm/oink) の個人用変更版です。バージョンは上流 0.3.8 + 0.0.1 = **0.3.9**、今回のビルドは **309002**（`v0.3.9`）です。[共有ショートカット](docs/scoped-shortcuts.md)では最大 5 組の名前付きマッピングを自由に作成し、トリガー、Windows/macOS の実行キー、対象デバイスを設定できます。初期設定には編集・削除可能な「デスクトップを表示」の例が 1 組だけあり、無効状態です。Windows の Win+D は再実行でウィンドウを復元します。専用設定ページと、初期状態で有効な受信スイッチを備えます。上流の自動更新は無効で、Windows x64 の正式版 MSI を手動で更新します。原作者の表示とライセンスを保持しています。

macOS ARM64 DMG/ZIP は ad-hoc 署名で Apple 公証なしです。共有ショートカットの全デバイスを 0.3.9 に更新してください。

ARM64 版は GitHub の Intel Mac でクロスコンパイルします。Mac の回帰テストと音声プラグインのテストは Intel で実行し、ARM64 の起動は実機で確認してください。[ビルドの詳細](docs/personal-release.md)。

## インストール

インストーラーと対応するソースコードは [GitHub Releases](https://github.com/loooinfo/oink/releases) から入手できます。

対応 OS とバージョン：

- **Mac**：Apple シリコン（arm64）、macOS 14.2 以降。Intel（x64）、macOS 14.2 以降（未テスト）
- **Windows**：x64、Windows 10 1809（ビルド 17763）以降、または Windows 11。22H2 より前の Windows 10 バージョンは未テストです。Windows 10 LTSC（LTSC 2019 / LTSC 2021 など）には WebView2 Runtime が付属しないため、先に Microsoft Edge WebView2 Runtime（Evergreen）をインストールしてください：https://developer.microsoft.com/microsoft-edge/webview2/

SmartScreen に「Windows によって PC が保護されました」と表示された場合は、選択肢が表示されたときに限り **詳細情報 → 実行** を選んでください。UAC では発行元が不明と表示されることがあります。

### スポンサー

このプロジェクトがお役に立てたなら、AI サブスクリプション費用の一部をご支援いただけるとうれしいです。そのトークンが Oink をより良くします。

<a href="https://ko-fi.com/hachiwii"><img alt="Ko-fi" src="https://ko-fi.com/img/githubbutton_sm.svg" height="36"></a>

## コントリビューション

コードをレビューできる人がいないため、背景の説明がないプルリクエストは受け付けていません。不具合の報告や機能のリクエストは [Issues](https://github.com/oinkvm/oink/issues) へお寄せください。問題を報告する際は、デバイスの環境、診断データ、再現手順、そして AI による調査の結論を添えていただけると助かります。実際の環境で使ってフィードバックをいただくことが、このプロジェクトへの最大の貢献です。

## よくある質問

**Oink は Deskflow をベースにしていますか、または Deskflow と互換性がありますか？**\
いいえ。Oink はゼロから作られたプロジェクトで、独自のピアツーピア（クライアント／サーバー型ではない）プロトコルを使っており、他のソフトウェア KVM とは互換性がありません。

**どれか 1 台をコントロール側として指定する必要がありますか？**\
いいえ。Oink はピアツーピア設計なので、どのデバイスにつないだキーボードとマウスでも他のデバイスを操作できます。

**トラックパッドのジェスチャーは共有できますか？**\
はい。ただし Windows のタッチパッドはテストされていません。

**OS をまたいだクリップボード共有やデバイス間のドラッグ＆ドロップに対応していますか？**\
はい。クリップボードはデバイス間で自動的に同期され、テキスト・画像・ファイルをあるデバイスから別のデバイスへ直接ドラッグできます。Chrome などのアプリに直接ドロップすることもできます。

**個人利用や商用利用のためにライセンスを購入する必要はありますか？**\
いいえ。Oink は GPL-3.0-only（追加条項付き）で公開されている自由ソフトウェアで、個人・商用を問わずどんな目的にも、追加のライセンスなしで利用できます。Oink やその改変版を配布する場合は、同じライセンスで完全なソースコードを提供し、原作者の表示とライセンス表記を残し、変更点を明示する必要があります。追加条項により、派生製品の宣伝に Oink の名称を使うこともできません。配布せず自分で使うためだけに改変する場合、これらの義務はありません。

## ライセンス

このプロジェクトは [GPL-3.0-only](LICENSE) と[追加条項](LICENSE-ADDITIONAL-TERMS.md)のもとで公開されています。
