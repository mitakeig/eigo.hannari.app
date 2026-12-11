# 開発計画 — eigo（eigo.hannari.app）

元仕様: `doc/eigo-app-spec.md`（draft v0.1。**ローカル専用・`.gitignore` 済みで公開リポジトリにはない**。本書中の「元仕様 §N」はこのファイルの節番号）／ 画面案: `doc/Eiken Grammar Trainer - Draft UI-png/`
進め方の参考: `../skyers/doc/dev-plans/`（Step ごとの計画 → 実装 → 結果ファイル）

## 前提と仕様からの変更点

| 項目 | 元仕様 | 本計画での決定 |
|---|---|---|
| バックエンド | Go（chi + Huma）+ SQLite/Postgres | **Laravel Rust 0.3.0（公式ベータ、2026-12-08 公開。Axum + Tokio + SQLx）+ PostgreSQL 17** |
| フロントエンド | Next.js PWA | **Laravel Rust 標準の Inertia v3 + React + TypeScript + Tailwind**（スターターキット）に **PWA を重ねる**（D-1） |
| 認証 | 2 アカウント・パスワード・長いセッション | 標準の認証機能を使い、**自己登録は閉じる**。アカウントは管理者が CLI で作成（生徒 1・管理者 1） |
| 学習ロジック | API 内 | **フレームワークから独立した純 Rust モジュール `sys/laravel/src/learning/`**（公式構成ではなく本計画の独自モジュール）。ベータの破壊的変更に備え、ここだけは単体で保てるようにする。DB 接着は公式の `sys/laravel/src/actions/`（役割は Step 01.4 で確認） |
| デプロイ | Docker + Traefik | skyers と同じ。PC でイメージをビルド → `docker save \| ssh docker load` → VPS で `deploy.sh` |
| API | `/api/*` の一覧 | 画面は Inertia のページ、操作（回答・開始など）は `routes/web.rs` の `/api` 配下の JSON（`api` グループはセッションなしのため使わない。D-1・Step 05 参照） |

### Laravel Rust 採用のリスク（ベータ）

- **現行は 0.3.0（1.0 ではない）。** 2026-11-29 の 0.1.0 から 10 日間で 9 回リリースされており、公式も「1.0 前は API・設定の破壊的変更がありうる」と明記している。0.x ではマイナー更新でも壊れうる。
- → `Cargo.toml` で `laravel-rust = "=0.3.0"` と **完全固定**し、更新は変更履歴を読んでから専用ブランチで行う。
- 公式ドキュメントで未確認の項目（Step 01 の確認作業で結論を出す）: Docker での本番配布、スケジューラの書式、API トークン（Sanctum 相当）の有無、Windows での `laravel` CLI と Rust 1.99 の動作。
- 規模は生徒 1 人。性能は問題にならない。選定理由は「学習目的と Laravel の開発体験」であり、失敗時の退路として **学習ロジックと DB スキーマはフレームワーク非依存**にしておく。

## フェーズ構成

| フェーズ | 内容 | Step |
|---|---|---|
| Phase 0 — 基盤 | リポジトリ・Laravel Rust の動作確認、VPS に空アプリを公開 | 01〜02 |
| Phase 1 — バージョン1（元仕様 §3、週末ビルド相当） | DB、学習ロジック、認証、問題取り込み、出題・回答、4 画面、PWA | 03〜09 |
| Release 1 | 通しテスト・本番公開・2 週間のパイロット（元仕様 §12） | 10 |
| Phase 2 — Later | 週次コンテンツ運用、土曜ボス、学校テストのミス入力、週次サマリー、通知、写真 | 11〜15 |
| Phase 3 | 読解・リスニング・ライティング、他の試験 | 未計画（パイロット後に決める） |

## 開発計画ファイル一覧

| # | ファイル | 内容 |
|---|---|---|
| 01 | [01_repo-devenv.md](01_repo-devenv.md) | リポジトリ、`laravel new --rust`、ローカル環境、CI、ベータ機能の確認 |
| 02 | [02_vps-deploy.md](02_vps-deploy.md) | Dockerfile、Traefik、Cloudflare DNS、空アプリの公開 |
| 03 | [03_database.md](03_database.md) | マイグレーション・モデル・トピックのシード |
| 04 | [04_learning-core.md](04_learning-core.md) | 間隔反復・習熟度・連続日数・出題選定（純 Rust、単体テスト） |
| 05 | [05_auth-roles.md](05_auth-roles.md) | 生徒/管理者、登録停止、CLI でのアカウント作成、ポリシー |
| 06 | [06_question-import-admin.md](06_question-import-admin.md) | 問題 JSON の取り込み・プレビュー・編集・承認・公開 |
| 07 | [07_rounds-attempts.md](07_rounds-attempts.md) | ラウンド開始・回答記録・復習・診断 30 問・集計 |
| 08 | [08_screens.md](08_screens.md) | Home・Question・Tower・Review 画面 |
| 09 | [09_pwa-a11y.md](09_pwa-a11y.md) | PWA、デザイントークン、アクセシビリティ |
| 10 | [10_test-release1.md](10_test-release1.md) | 通しテスト・バックアップ・本番公開・パイロット |
| 11 | [11_later.md](11_later.md) | 週次コンテンツ運用（個別ファイルは着手前に作る） |
| 12 | [12_boss-school-mistakes.md](12_boss-school-mistakes.md) | 土曜ボスラウンド、学校テストのミス入力（本人専用の自作問題） |
| 13 | [13_weekly-summary.md](13_weekly-summary.md) | 週次サマリー（生徒と管理者が同じ内容を見る） |
| 14 | [14_reminders.md](14_reminders.md) | 穏やかなリマインド（**メール**。Step 16 の SES を使う。1 日 1 回、生徒が時刻を選ぶ。Web Push は作らない） |
| 15 | [15_photos.md](15_photos.md) | 写真のパーソナライズ（端末内のみ） |
| 16 | [16_mail-2fa.md](16_mail-2fa.md) | AWS SES によるメール送信（`info@mail.hannari.app`）、メールの 6 桁コードによる 2 段階認証、`support@hannari.app` の手動送受信（Step 10 の後。11〜15 と独立） |

## 依存関係

```
01 ─→ 02（空アプリ公開。以後、各 Step の完了ごとに公開できる）
01 ─→ 03 DB ─→ 05 認証
       │
       └→ 04 学習ロジック（DB 非依存。03 と並行可）
03・04 ─→ 06 問題取り込み ─→ 07 出題・回答 ─→ 08 画面 ─→ 09 PWA
05 ─→ 06, 07
02〜09 ─→ 10 Release 1 ─→ 11〜15
10 ─→ 16 メール送信・2FA ─→ 14 リマインド（メール）
```

## 技術スタック

| 層 | 採用 | 備考 |
|---|---|---|
| Backend | Laravel Rust（`laravel-rust` crate、`laravel::prelude::*`）, Rust 1.99+ | Axum / Tokio / SQLx。版を固定 |
| DB | PostgreSQL 17（`database-postgres` feature） | `laravel migrate`。マイグレーションは前進のみ |
| Frontend | Inertia v3 + React + TypeScript + Tailwind + Vite | SSR は使わない（不要） |
| PWA | `vite-plugin-pwa` | Inertia のページは基本オンライン前提。アプリシェルと「オフライン表示」だけ（D-1） |
| Queue | DB キュー | 当面は不要。通知（Step 14）で使う |
| Infra | Docker Compose + Traefik v3 + Cloudflare（`hannari.app` ゾーン） | skyers と同一 VPS・同一 Traefik を共有 |
| テスト | `#[laravel::test]`（`cargo test`）、`cargo clippy`、`npm run check`、Playwright（通し 1 本） | |

## 実データと個人情報の扱い（全 Step 共通）

- 利用者は高校生 1 人。学習履歴は個人情報として扱う。（Step 16 で 2FA 用のメールアドレスだけを保存する。実在のアドレスはリポジトリ・ログ・画面に出さない。）リポジトリは **public**（2026-12-10 決定）。サーバー情報・runbook・認証情報・実データは `.gitignore` で除外し、コミットしない。
- `.env`・`APP_KEY`・DB ダンプ・実際の回答履歴をコミットしない。開発・テストは架空データのみ。
- 解析ツール・広告・外部 CDN なし（フォントは自前配信）。
- 写真（Step 15）はサーバーに送らず端末内（IndexedDB）のみ。
- 問題文に実在の人物名・歌詞・記事の転載を入れない（元仕様 §7 コンテンツ規則）。承認前（`draft`）の問題は生徒に出さない。
- ログに回答内容以外の個人情報・セッション情報を出さない。

## 未決事項

実装を止めず、仮の既定値で進める。

| ID | 内容 | 仮の既定値 | 影響 Step |
|---|---|---|---|
| D-1 | Inertia（サーバー描画）か、API + 別 SPA か | **Inertia**（標準・最短）。回答などの操作だけ JSON。オフライン回答は対象外 | 07〜09 |
| D-2 | 目標級と試験日（元仕様 §13-1） | 準2級・日付は未設定（設定画面で入力） | 03, 08 |
| D-3 | 1 日の目安時間・通知の有無（§13-4,5） | 通知なし。1 日 3 ラウンド | 08, 14 |
| D-4 | 使用端末（§13-3） | スマホ（iPhone 想定）ファースト、PC でも崩れない | 09 |
| D-5 | トピック一覧と学校教科書の順（§13-6） | 元仕様 §7 の 12 トピック。`topics.sort_order` で後から変更 | 03 |
| D-6 | 初期問題 | 既存 `eiken-kpop-quiz-batch1.json`（10 問）＋基礎問題を追加。診断 30 問に足りないぶんの作成 | 06, 07 |
| D-7 | Laravel Rust のベータ版アップグレード方針 | 0.3.0 に完全固定。更新は各 Step の区切りで、変更履歴を読んでから専用ブランチで行う（機能追加と同じブランチで行わない） | 全体 |
| D-9 | Laravel Rust の公式リポジトリの所在 | **解決**: `laravel/rust-framework`（`cargo metadata` の `repository`）。変更履歴は同梱の `docs/upgrade.md` | 01 |
| D-8 | 本番配布（Docker 化）が公式ドキュメントにない | 自前 Dockerfile（node → rust → debian-slim）。**Step 01 で単一バイナリ + `sys/laravel/public/` `sys/laravel/resources/views/` `sys/laravel/storage/` で動くことを確認済み**（実現可） | 01, 02 |
| D-10 | 2FA の確認コードの宛先（Step 16） | 各アカウントが自分のアドレス。生徒に自分のアドレスがなければ親が管理するアドレス | 16 |
| D-11 | SES のサンドボックス（Step 16） | サンドボックスのまま宛先 2 つを検証済み ID にする。必要なら本番アクセスを申請 | 16 |
| D-12 | 「この端末を信頼」（Step 16） | 作らない | 16 |
| D-13 | `support@hannari.app` の受信方法（Step 16） | Cloudflare Email Routing で転送、送信は SES SMTP | 16 |
| D-14 | 復旧コード（Step 16） | 作らない。復旧は管理者の CLI | 16 |
| D-15 | 2FA を課すアカウント（Step 16） | 管理者と生徒の両方 | 16 |
| D-16 | ボスの期間・問題数・クリア基準（Step 12） | 土日・5〜10 問・70%・目標とストリークに数える | 12 |
| D-17 | 学校のミスを管理者が読めるか（Step 12） | 読めない（件数のみ） | 12, 13 |
| D-18 | 週次サマリーの項目・期間・メール配信（Step 13） | 件数と傾向のみ（問題の中身なし）・8 週・配信なし | 13 |
| D-19 | リマインドの方式と文面（Step 14） | **メール（2026-12-11 決定。確実に届くため）**・固定の穏やかな文・リンクなし | 14 |
| D-21 | リマインドの宛先（Step 14） | 2FA と同じアドレス（親が管理するなら親にも届くと伝える） | 14 |
| D-20 | 写真の枚数・サイズ・ごほうび条件（Step 15） | 8 枚・長辺 1000px・定着／7 日連続／初ボスクリア | 15 |
