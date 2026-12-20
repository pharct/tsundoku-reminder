# 積読リマインダー（tsundoku-reminder）

FDE人材育成コミュニティ **MUSUBI** のNote記事のために作ったサンプルアプリです。[Laravel for Rust](https://laravel.com/rust/docs) を、Rustエンジニアの視点で試した内容をそのまま置いています。

- Note記事: <!-- NOTE_URL: 公開後にここへ記事のリンクを貼る -->（準備中）

> 記事の説明用のサンプルです。本番運用を想定した作りにはなっていません（たとえば登録時のメール確認がありません）。

## どんなアプリか

あとで読みたい記事のURLを保存しておくと、未読のまま放置したときにメールで知らせてくれます。

- URLを保存すると、ページのタイトルをバックグラウンドで取得する（ジョブ）
- 未読のまま3日後・7日後に催促メールを送る（ワークフロー）
- 毎週月曜8:00（JST）に未読の一覧をメールで送る（スケジューラー）
- タグ付け、既読／未読の切り替え、ユーザー登録・ログイン

## 使っているもの

| 領域           | 技術                                                  |
| -------------- | ----------------------------------------------------- |
| バックエンド   | Rust / Laravel for Rust 0.4（axum + Tokio）           |
| フロントエンド | Inertia v3 / React 19 / TypeScript / Tailwind CSS v4  |
| データベース   | PostgreSQL 17（セッション・キャッシュ・キューも同じDB） |

## 動かし方

Rust 1.99以上、Node.js 22.18以上（または24.11以上）、Dockerが必要です。

```sh
# 1. データベースを起動する（127.0.0.1:5433）
docker compose up -d

# 2. 設定ファイルを用意する
cp .env.example .env
cargo run -- key:generate

# 3. 依存パッケージを入れてテーブルを作る
npm install
cargo run -- migrate

# 4. サーバー・キューワーカー・スケジューラー・Viteをまとめて起動する
npm run dev
```

<http://localhost:8000> を開きます。`laravel` CLIを入れている場合は、`cargo run --` を `laravel` に、`npm run dev` を `laravel dev` に読み替えられます。

メールは既定で `MAIL_MAILER=log` なので、実際には送信されずログに出力されます。

## 記事で触れている箇所

| 内容                                   | ファイル                                                                         |
| -------------------------------------- | -------------------------------------------------------------------------------- |
| ルート定義                             | `src/routes/web.rs`                                                              |
| モデルと認可ポリシー                   | `src/models/bookmark.rs`                                                         |
| ハンドラと入力のバリデーション         | `src/http/handlers/bookmarks.rs`                                                 |
| タイトル取得ジョブ                     | `src/jobs/fetch_bookmark_title.rs`、`src/actions/titles.rs`                      |
| 催促ワークフロー                       | `src/workflows/remind_unread_bookmark.rs`                                        |
| 週次ダイジェストとスケジュール         | `src/jobs/send_weekly_digest.rs`、`src/console/mod.rs`                           |
| メール                                 | `src/mail.rs`、`resources/views/mail/`                                           |
| 画面                                   | `resources/js/pages/`                                                            |
| テスト                                 | `tests/`                                                                         |

## テスト

```sh
cargo test
cargo clippy --all-targets
npm run types:check
npm run check
```

## ライセンス

[MIT License](LICENSE.md)。`laravel new --rust` が生成するひな形を元にしています。
