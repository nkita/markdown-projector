# markdown-viewer

軽量な Markdown 表示専用アプリケーションです。

## 必要環境

- Rust

## 起動

```sh
cargo run
```

## 開発

```sh
cargo test
cargo build
```

リリースビルド:

```sh
cargo build --release
```

## Windows

GitHub Actions の Windows ビルドでは、以下の成果物を生成します。

- `markdown-viewer.exe`: ポータブル実行ファイル
- `markdown-viewer-setup.exe`: Windows インストーラー

リリース版の Windows 実行ファイルは GUI subsystem でビルドされるため、通常のデスクトップアプリとして起動してもコマンドプロンプトは表示されません。

## サンプル

動作確認用の Markdown は `sample.md` にあります。
