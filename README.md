# GitHub Stars Introduction

GitHubのスター順でリポジトリを収集し、Marp形式のプレゼンテーションスライドを自動生成するRust製CLIツール。

## 特徴

- GitHub Search APIを使用してスター数上位のリポジトリを取得
- 検索クエリで言語やトピックを絞り込み可能
- [Marp](https://marp.app/)形式のMarkdownスライドを自動生成
- Rust学習者向けの詳細なコメント付き

## インストール

```bash
# リポジトリをクローン
git clone https://github.com/ereferen/github_stars_introduction.git
cd github_stars_introduction

# ビルド
cargo build --release

# バイナリをパスに追加（オプション）
cp target/release/github_stars_introduction ~/.local/bin/
```

## 使い方

```bash
# デフォルト（スター数10000以上から10件取得）
cargo run

# Rust言語のリポジトリから5件取得
cargo run -- --query "language:rust" --count 5

# CLIツールのトピックで検索
cargo run -- --query "topic:cli" --count 7 --output cli_tools.md

# 機械学習関連のPythonリポジトリ
cargo run -- --query "language:python machine-learning" --count 10
```

### オプション

| オプション | 短縮形 | 説明 | デフォルト |
|-----------|--------|------|-----------|
| `--query` | `-q` | 検索クエリ（GitHub検索構文） | `stars:>10000` |
| `--count` | `-c` | 取得するリポジトリ数 | `10` |
| `--output` | `-o` | 出力ファイル名 | `slides.md` |
| `--token` | `-t` | GitHub Personal Access Token | 環境変数 `GITHUB_TOKEN` |

### GitHub検索構文の例

- `language:rust` - Rust言語のリポジトリ
- `topic:cli` - CLIトピックを持つリポジトリ
- `stars:>1000` - スター1000以上
- `created:>2024-01-01` - 2024年以降に作成

## 生成されるスライド

1. **タイトルスライド** - プレゼンテーションの表紙
2. **目次** - 全リポジトリの一覧
3. **各リポジトリの紹介** - 説明、スター数、フォーク数、言語、トピック
4. **まとめ** - 言語分布の統計

## Marpでの表示

生成された `.md` ファイルは以下の方法で表示できます：

- [Marp for VS Code](https://marketplace.visualstudio.com/items?itemName=marp-team.marp-vscode) - VS Code拡張機能
- [Marp CLI](https://github.com/marp-team/marp-cli) - コマンドラインツール

```bash
# PDFに変換
npx @marp-team/marp-cli slides.md --pdf

# HTMLに変換
npx @marp-team/marp-cli slides.md --html
```

## 開発

```bash
# テスト実行
cargo test

# 単一テスト実行
cargo test test_format_number

# ドキュメント生成
cargo doc --open
```

## ライセンス

MIT
