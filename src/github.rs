//! # GitHub APIクライアントモジュール
//!
//! このモジュールはGitHub REST APIとの通信を担当する。
//! octocrabクレートを使用してAPIを呼び出し、リポジトリ情報を取得する。

// ========================================
// 必要なインポート
// ========================================
use anyhow::{Context, Result};  // エラーハンドリング用
use serde::{Deserialize, Serialize};  // JSONシリアライズ/デシリアライズ用

// ========================================
// データ構造の定義
// ========================================

/// リポジトリ情報を表す構造体。
///
/// GitHub APIから取得した情報のうち、スライド生成に必要な情報のみを保持する。
/// #[derive(Debug, Clone, Serialize, Deserialize)]は以下の機能を自動生成:
/// - Debug: {:?}でデバッグ出力可能
/// - Clone: 値のコピーが可能
/// - Serialize: Rust構造体 → JSON変換
/// - Deserialize: JSON → Rust構造体変換
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Repository {
    /// リポジトリの完全名（例: "rust-lang/rust"）
    pub full_name: String,

    /// リポジトリの説明（省略可能なのでOption型）
    /// Option<T>はRustで「値があるかないか」を表す型
    /// Some(値) または None のどちらかになる
    pub description: Option<String>,

    /// スター数
    pub stargazers_count: u64,

    /// リポジトリのURL
    pub html_url: String,

    /// 主要なプログラミング言語（省略可能）
    pub language: Option<String>,

    /// トピック（タグ）のリスト
    /// Vec<T>は可変長配列（Rustではベクタと呼ぶ）
    #[serde(default)]  // JSONに含まれない場合は空のVecを使用
    pub topics: Vec<String>,

    /// フォーク数
    #[serde(default)]
    pub forks_count: u64,

    /// オープンなIssue数
    #[serde(default)]
    pub open_issues_count: u64,
}

// ========================================
// GitHubクライアント
// ========================================

/// GitHub APIクライアント。
///
/// octocrabを内部で使用し、リポジトリ検索機能を提供する。
pub struct GitHubClient {
    /// octocrabのインスタンス
    /// octocrab::Octocrabは非同期HTTPクライアントを内包している
    octocrab: octocrab::Octocrab,
}

// implブロック: 構造体にメソッドを実装する
impl GitHubClient {
    /// 新しいGitHubクライアントを作成する。
    ///
    /// # 引数
    /// - `token`: GitHub Personal Access Token（オプション）
    ///
    /// # 戻り値
    /// - `Result<Self>`: 成功時はGitHubClient、失敗時はエラー
    ///
    /// # 注意
    /// トークンなしでもAPIは使用可能だが、レート制限が厳しい（60回/時間）。
    /// トークンありだと5000回/時間まで使用可能。
    pub fn new(token: Option<String>) -> Result<Self> {
        // octocrabのビルダーパターンでインスタンスを作成
        // ビルダーパターン: 複雑なオブジェクトを段階的に構築する設計パターン
        let mut builder = octocrab::Octocrab::builder();

        // トークンがある場合は認証を設定
        // if let Some(x) = option は、Optionが Some の場合のみ実行
        if let Some(token) = token {
            // personal_token()で認証トークンを設定
            builder = builder.personal_token(token);
        }

        // ビルダーからOctocrabインスタンスを構築
        // .context()はanyhowの機能で、エラーに追加情報を付与
        let octocrab = builder
            .build()
            .context("GitHubクライアントの初期化に失敗しました")?;

        // Self は impl GitHubClient 内では GitHubClient と同じ意味
        Ok(Self { octocrab })
    }

    /// リポジトリを検索する。
    ///
    /// GitHub Search APIを使用して、指定されたクエリに一致するリポジトリを
    /// スター数の降順で取得する。
    ///
    /// # 引数
    /// - `query`: 検索クエリ（GitHub検索構文が使用可能）
    /// - `count`: 取得するリポジトリ数
    ///
    /// # 戻り値
    /// - `Result<Vec<Repository>>`: リポジトリのリスト
    ///
    /// # 例
    /// ```ignore
    /// let repos = client.search_repositories("language:rust", 10).await?;
    /// ```
    pub async fn search_repositories(
        &self,       // &self: このメソッドはGitHubClientの参照を受け取る（不変借用）
        query: &str, // &str: 文字列スライス（文字列への参照）
        count: u8,
    ) -> Result<Vec<Repository>> {
        // 検索クエリにソート条件を追加
        // format!マクロで文字列を生成
        let search_query = format!("{} sort:stars-desc", query);

        println!("🔄 GitHub APIにリクエスト中...");

        // octocrabのsearch APIを使用
        // .await で非同期処理の完了を待つ
        // ? 演算子でエラーを上位に伝播
        let result = self
            .octocrab
            .search()
            .repositories(&search_query)
            .per_page(count)  // 1ページあたりの件数
            .send()
            .await
            .context("GitHub APIへのリクエストに失敗しました")?;

        // 検索結果をRepository構造体に変換
        // iter()でイテレータを作成し、map()で各要素を変換
        // collect()でVecに集約
        let repos: Vec<Repository> = result
            .items
            .into_iter()  // イテレータに変換（所有権を移動）
            .map(|repo| {
                // クロージャ: |引数| 処理 の形式で無名関数を定義
                Repository {
                    full_name: repo.full_name.unwrap_or_default(),
                    description: repo.description,
                    stargazers_count: repo.stargazers_count.unwrap_or(0) as u64,
                    html_url: repo.html_url
                        .map(|url| url.to_string())
                        .unwrap_or_default(),
                    // language は serde_json::Value の可能性があるので文字列に変換
                    language: repo.language.and_then(|v| v.as_str().map(|s| s.to_string())),
                    topics: repo.topics.unwrap_or_default(),
                    forks_count: repo.forks_count.unwrap_or(0) as u64,
                    open_issues_count: repo.open_issues_count.unwrap_or(0) as u64,
                }
            })
            .collect();

        Ok(repos)
    }
}

// ========================================
// 単体テスト
// ========================================
// #[cfg(test)]属性で、テスト時のみコンパイルされるモジュールを定義
#[cfg(test)]
mod tests {
    use super::*;  // 親モジュールの全てをインポート

    /// Repository構造体のシリアライズ/デシリアライズをテスト
    #[test]
    fn test_repository_serde() {
        let repo = Repository {
            full_name: "test/repo".to_string(),
            description: Some("Test repository".to_string()),
            stargazers_count: 100,
            html_url: "https://github.com/test/repo".to_string(),
            language: Some("Rust".to_string()),
            topics: vec!["rust".to_string(), "cli".to_string()],
            forks_count: 10,
            open_issues_count: 5,
        };

        // JSONにシリアライズ
        let json = serde_json::to_string(&repo).unwrap();

        // JSONからデシリアライズ
        let parsed: Repository = serde_json::from_str(&json).unwrap();

        // 値が一致することを確認
        // assert_eq!マクロで等価性をテスト
        assert_eq!(parsed.full_name, repo.full_name);
        assert_eq!(parsed.stargazers_count, repo.stargazers_count);
    }
}
