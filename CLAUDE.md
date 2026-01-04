# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## プロジェクト概要

GitHubのスター順でリポジトリを収集し、Marp形式のプレゼンテーションスライドを自動生成するRust製CLIツール。

## ビルド・実行コマンド

```bash
# ビルド
cargo build

# リリースビルド（最適化あり）
cargo build --release

# テスト実行
cargo test

# 単一テスト実行
cargo test test_format_number

# 実行（デフォルト: スター数10000以上から10件取得）
cargo run

# オプション指定例
cargo run -- --query "language:rust" --count 5 --output slides.md

# ヘルプ表示
cargo run -- --help
```

## アーキテクチャ

```
src/
├── main.rs      # CLIエントリーポイント（clap による引数パース）
├── github.rs    # GitHub API クライアント（octocrab 使用）
└── marp.rs      # Marp Markdown スライド生成
```

### モジュール構成

- **main.rs**: `clap::Parser` でCLI引数を定義し、`#[tokio::main]` で非同期処理を起動
- **github.rs**: `octocrab::Octocrab` をラップした `GitHubClient` 構造体でリポジトリ検索を実行
- **marp.rs**: `Repository` のスライスから Marp フロントマター付きMarkdownを生成

### 主要な型

- `Repository` (github.rs): リポジトリ情報を保持する構造体
- `GitHubClient` (github.rs): GitHub API との通信を担当
- `Args` (main.rs): CLI引数を表す構造体

## 依存クレート

- **octocrab**: GitHub REST API クライアント
- **tokio**: 非同期ランタイム
- **clap**: CLI引数パーサー（derive + env 機能）
- **serde/serde_json**: JSON シリアライズ
- **anyhow**: エラーハンドリング

## 環境変数

- `GITHUB_TOKEN`: GitHub Personal Access Token（オプション、レート制限緩和用）

## 学習用コメント

コード内には Rust 学習者向けの詳細なコメントが含まれている。所有権、借用、Option型、非同期処理、イテレータなどの概念を説明している。
