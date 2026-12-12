# Step 01 — リポジトリ・Laravel Rust 環境・ベータ機能の確認

**フェーズ:** Phase 0　**依存:** なし

## ゴール

`eigo/` を Git リポジトリにし、`laravel new --rust` のアプリがローカルで動く。ベータ機能のうち本計画が頼るものを小さな検証（スパイク）で確かめ、結果を記録する。

## タスク

### 1.1 リポジトリ

- [x] `eigo/` で `git init`、GitHub の **public** リポジトリ（`github.com/mitakeig`）に接続。公開前に `.gitignore`（秘密情報・サーバー情報・runbook・dev-results を除外）が効いていることを `git status` で確認し、初回コミットに含めない
- [x] `.gitignore`: `target/`, `node_modules/`, `.env*`（`.env.example` 除く）, `sys/laravel/storage/`, `tmp/`, `backups/`
- [x] `CLAUDE.md` 作成（skyers の作業ルールを踏襲: 「implement dev-plan-XX」の指示があるまで実装しない／1 Step ごとに結果ファイル `doc/dev-results/` を作成／個人情報ルール）

### 1.2 ツール導入（Windows / PowerShell）

- [x] Rust 1.99 以上（rustup）、Node.js LTS、Git、Docker Desktop
- [x] `laravel` CLI: `powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"`。`laravel --version` で Herd/Composer 版に隠れていないか確認
- [x] `laravel new app-tmp --rust`（スターターキット: React）→ 動作確認後、本体を **`sys/laravel/`** に配置。Laravel プロジェクトに含まれないものは別ディレクトリ（`sys/deploy/` = Docker・サーバー関連、スキャフォールド付属の `AGENTS.md` と `.agents/skills/` は `sys/laravel/` 直下（2026-12-12 に `sys/agents/` から戻した）、`sys/Makefile`）。リポジトリ直下は `doc/`・`sys/`・`CLAUDE.md`・`.gitignore`・`.github/` のみ（2026-12-10 ユーザー指示）。クレート名は `eigo`（`Cargo.toml` の `[package] name`。ライブラリ名は常に `app`）
- [x] `Cargo.toml` で `laravel-rust = "=0.3.0"`（現行。2026-12-08 公開、**1.0 ではなくベータ**）と **完全固定**。`Cargo.lock` もコミット
- [x] 公式リポジトリの所在を確認（`laravel/rust` か `laravel/rust-framework`。D-9）し、変更履歴・Issue の参照先を `dev-results/01` に記録
- [x] 新版が出ていないか `cargo search laravel-rust` / crates.io で確認し、採用版を結果ファイルに記録（版はこの時点のものを使う）

### 1.3 ローカル環境

- [x] `sys/deploy/compose.dev.yml`: `postgres:17`、`127.0.0.1:5432`、ボリューム `eigo-pg-dev`
- [x] `.env.example`: `APP_ENV=local`, `DB_CONNECTION=postgres`, `DATABASE_URL`、`APP_KEY` は空（CLI が生成）
- [x] `sys/Makefile`（`sys/` で実行。Git Bash 前提）: `db-up`, `migrate`(=`laravel migrate`), `dev`(=`laravel dev`), `test`(=`cargo test` + `npm run check`), `lint`(=`cargo fmt --check` + `cargo clippy --all-targets`), `build`
- [x] `/up` ヘルスチェックが 200 を返す

- [x] **コンテナ版の開発環境**（ホストに Rust/Node がなくても動く）: `sys/deploy/Dockerfile.dev`（rust:1.100 + Node 22）、`sys/deploy/dev-entrypoint.sh`（`.env`・`APP_KEY`・`npm ci`・マイグレーションを初回に自動実行）、`compose.dev.yml` の `app` サービス（プロファイル `full`）。`make up` で PostgreSQL + アプリ + Vite が起動（http://localhost:8000）。`node_modules`・`target`・cargo レジストリは名前付きボリューム。ホストで動かす場合は従来どおり `make db-up` + `make dev`

### 1.4 ベータ機能の確認（スパイク。結果は `dev-results/01` に書く）

- [x] 公式ドキュメントの routing / database / auth / scheduling / testing / deployment を読み、D-8 と下記を確認:
  - [x] **本番ビルド**: `cargo build --release` が単一バイナリになるか。Inertia のビルド成果物（`sys/laravel/public/build`）の配置と配信方法
  - [x] **登録の無効化**: 標準の登録ルートを外せるか（Step 05）
  - [x] **テスト**: `#[laravel::test]` で DB を使うテスト（`refresh_database`）が書けるか
  - [x] **スケジューラ**: 日次タスクの書き方（Step 14 で使う。無ければ cron + CLI コマンドで代替）
  - [x] **業務ロジックの置き場所**: 公式の `sys/laravel/src/actions/` の役割と、公式が推奨するロジックの置き方（フレームワークの型を受け取るか）を確認。結論に従い、DB 読み書き・呼び出しの接着は `actions/` に置く（`sys/laravel/src/learning/` は公式構成ではなく本計画の独自モジュール）
  - [x] **CLI コマンド自作**: アカウント作成・問題取り込みの artisan 相当コマンドを `sys/laravel/src/` に足せるか
- [x] 確認できなかった機能は代替案（例: 自前 Axum ルートで補う）を `dev-results/01` に記す

### 1.5 CI（GitHub Actions）

- [ ] (保留: GitHub に push して Actions が緑になることの確認。push はユーザーの指示待ち) `ci.yml`: `cargo fmt --check` + `cargo clippy` + `cargo test`（PostgreSQL サービス）、`npm ci` + `npm run check` + `npm run build`
- [x] Cargo のキャッシュを有効化（Rust のビルドは遅いため）

## 確認結果の要約（詳細は `dev-results/01`）

- 公式ドキュメントは **クレートに同梱**（`~/.cargo/registry/src/*/laravel-rust-0.3.0/docs/`。`node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs` で場所が分かる）。以後はこれを一次情報とする。
- 本番ビルド: 単一バイナリ（release 約 30MB、マイグレーション内蔵）+ `sys/laravel/public/` + `sys/laravel/resources/views/` + `sys/laravel/storage/`。実際に release をビルドし、`APP_ENV=production` で `/up`・`/`・`/build/assets/*` が 200 を確認。
- 登録ルート: スキャフォールドには **ログイン・登録・ログアウトのルート自体がない**（`/register` は 404）。ログインは自作（Step 05）。
- テスト: `#[laravel::test]` + `refresh_database`（テストごとに DB コピー、ロールバック）で、DB 書き込みと CLI コマンド呼び出しのテストが動作。
- CLI コマンド自作: `#[command("user:create")]` で可（`Console` でパスワード入力プロンプトあり）。
- スケジューラ: `#[schedule::tasks]`。本番は cron で毎分 `schedule:run`（Step 14）。
- 業務ロジック: 公式は `sys/laravel/src/actions/`（再利用可能なドメイン操作）を推奨。`learning/` は純計算、`actions/` は DB 接着という分担で問題なし。
- 公式リポジトリは `laravel/rust-framework`（D-9 解決）。破壊的変更の記録は同梱の `docs/upgrade.md`（0.3.0 で CSRF 不一致が 419 → 403 に変更など、既に 0.x 間で変更あり）。

## 完了条件

- 新しい PC で clone → `make db-up && laravel migrate && laravel dev` で `http://127.0.0.1:8000` が開き、`/up` が 200
- 1.4 の各項目に「可／不可／代替案」が記録されている
- CI が緑
