//! # GitHub Stars Introduction
//!
//! GitHubのスター順でリポジトリを収集し、Marpスライドを生成するCLIツール。
//!
//! ## 使い方
//! ```bash
//! # 全体からスター順で上位10件を取得
//! github_stars_introduction --count 10
//!
//! # 検索クエリを指定（例: Rustの機械学習関連）
//! github_stars_introduction --query "language:rust machine-learning" --count 5
//! ```

// ========================================
// モジュールの宣言
// ========================================
// modキーワードで別ファイルのモジュールを読み込む
// Rustでは、mod xxx; と書くと src/xxx.rs または src/xxx/mod.rs を探す
mod github;  // GitHub API関連の処理
mod marp;    // Marpスライド生成関連の処理

// ========================================
// 外部クレートのインポート
// ========================================
// useキーワードで外部クレートの型や関数をスコープに持ち込む
use anyhow::Result;  // anyhowクレートのResult型（エラーハンドリングを簡潔に）
use clap::Parser;    // clapクレートのParserトレイト（CLIパーサーの自動生成）

// ========================================
// CLI引数の定義
// ========================================
/// コマンドライン引数を表す構造体。
///
/// #[derive(Parser)]を付けることで、clapが自動的にCLIパーサーを生成する。
/// 各フィールドがコマンドライン引数に対応する。
#[derive(Parser, Debug)]
#[command(
    name = "github_stars_introduction",
    about = "GitHubのスター順でリポジトリを収集し、Marpスライドを生成する",
    version
)]
struct Args {
    /// 検索クエリ（省略時はスター数上位を取得）
    ///
    /// GitHub検索構文が使用可能:
    /// - language:rust → Rust言語のリポジトリ
    /// - topic:cli → CLIトピックを持つリポジトリ
    /// - stars:>1000 → スター1000以上
    #[arg(short, long, default_value = "stars:>10000")]
    query: String,

    /// 取得するリポジトリ数（5〜10を推奨）
    #[arg(short, long, default_value = "10")]
    count: u8,

    /// 出力ファイル名（.md拡張子）
    #[arg(short, long, default_value = "slides.md")]
    output: String,

    /// GitHub Personal Access Token（省略時は環境変数GITHUB_TOKENを使用）
    ///
    /// トークンなしでもAPIは使用可能だが、レート制限が厳しくなる（60回/時間）
    /// トークンありだと5000回/時間まで可能
    #[arg(short, long, env = "GITHUB_TOKEN")]
    token: Option<String>,
}

// ========================================
// メイン関数
// ========================================
/// プログラムのエントリーポイント。
///
/// #[tokio::main]マクロにより、非同期関数をmain関数として使用できる。
/// Rustの標準では非同期main関数は許可されていないため、
/// このマクロがtokioランタイムを起動し、非同期処理を実行する。
#[tokio::main]
async fn main() -> Result<()> {
    // コマンドライン引数をパース
    // Parser::parse()はclapが自動生成したパーサーを呼び出す
    let args = Args::parse();

    // 引数の内容を表示（デバッグ用）
    println!("🔍 検索クエリ: {}", args.query);
    println!("📊 取得数: {}", args.count);
    println!("📄 出力ファイル: {}", args.output);

    // GitHubクライアントを初期化
    // 引数のトークン、または環境変数からトークンを取得
    let client = github::GitHubClient::new(args.token)?;

    // リポジトリを検索
    // awaitキーワードで非同期処理の完了を待つ
    let repos = client.search_repositories(&args.query, args.count).await?;

    // 取得結果を表示
    println!("\n✅ {}件のリポジトリを取得しました\n", repos.len());
    for (i, repo) in repos.iter().enumerate() {
        println!(
            "{}. {} ⭐{} - {}",
            i + 1,
            repo.full_name,
            repo.stargazers_count,
            repo.description.as_deref().unwrap_or("(説明なし)")
        );
    }

    // Marpスライドを生成
    let markdown = marp::generate_marp_slides(&repos);

    // ファイルに書き出し
    // std::fs::writeは同期的なファイル書き込み
    // 小さいファイルなので非同期にする必要はない
    std::fs::write(&args.output, &markdown)?;
    println!("\n📝 スライドを {} に保存しました", args.output);

    // 成功を示すOk(())を返す
    // ()はユニット型（値がないことを表す）
    Ok(())
}
