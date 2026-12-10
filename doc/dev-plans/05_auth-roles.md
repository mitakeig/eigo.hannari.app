# Step 05 — 認証・ロール

**フェーズ:** Phase 1　**依存:** 03

## ゴール

生徒 1 人・管理者 1 人だけがログインできる。他人は登録できない。生徒は自分のデータだけ、管理画面は管理者だけ。

## タスク

- [x] スキャフォールドには認証ルートがない（Step 01 で確認）。**ログインページ・ログイン処理・ログアウトを自作**する（`#[laravel::auth::page(login)]`、`auth.attempt(...)`、Inertia ページ `auth/Login`）。登録・メール認証・ソーシャルログイン・パスワードリセットのルートは作らない
- [x] ログイン ID は `users.login_name`（`#[auth(username)]`）。実在のメールアドレスは保存しない（`users.email` は NULL 可にした）。決定は結果ファイルに記録
- [x] セッションガードは 1 種類のみ（公式の制約）。ロールは `User` の `role` 列とポリシー（`#[policy]`）で判定
- [x] アカウント作成 CLI: `eigo user:create --role student|admin --name ...`（パスワードは対話入力。引数・履歴に残さない）。管理者は 1 人まで
- [x] セッションを長めに（生徒: 最終利用から 30 日）。Cookie は HttpOnly・Secure・SameSite=Lax
- [x] ログイン試行制限: `laravel::rate_limit::{check, hit, clear}`（失敗時のみカウント。キーは名前+IP）
- [x] ポリシー（`src/policies/`）: `attempts`・`review_items`・`settings`・`daily_progress` は本人のみ（他人の行は 404）。`/admin/*` は `require_role(Role::Admin)` で admin のみ（生徒には 404）
- [x] 管理者が生徒の画面を見るのは「週次サマリー」（Step 13）に限る。生徒本人も同じ内容を見られる（元仕様 §2・§11）
- [x] 全ルート（`route:list`）に認可の有無を確認する **認可マトリクステスト**を作り、ルート追加時に更新する
- [x] レスポンスに `Cache-Control: no-store`（グローバルミドルウェア `private_responses`。`/build/` の成果物は `immutable`。`/up` は対象外）
- [x] `noindex`（検索エンジン対象外）

## 完了条件

- 未ログインで `/` を開くとログインへ。`/register` は 404
- 生徒で `/admin/*` は 403/404、管理者は表示できる
- 認可マトリクステストが通る

## 実装時の決定・差異（Step 05）

- **`routes/api.rs` は作らない（削除した）。** `api` グループは**セッションなし（ステートレス）**で、`auth.attempt`・`Authenticated<User>` が使えない。回答などの JSON は Step 07 で `web.rs` の `/api` 配下に置く（セッション + CSRF が効く。Inertia の `router`/`fetch` から使う）。`/api/version`（公開）も削除した。
- `/broadcasting/auth`（`.channels(...)`）の登録をやめた（ブロードキャストは使わない）。
- `app.html` の外部フォント CDN（fonts.bunny.net）を削除した（外部 CDN 禁止）。フォントの自前配信は Step 08/09。
- ログイン後の遷移先は `/`（`Home` ページ。実画面は Step 08）。
