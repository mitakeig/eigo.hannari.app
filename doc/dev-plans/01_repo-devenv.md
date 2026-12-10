# Step 01 — リポジトリ・Laravel Rust 環境・ベータ機能の確認

**フェーズ:** Phase 0　**依存:** なし

## ゴール

`eigo/` を Git リポジトリにし、`laravel new --rust` のアプリがローカルで動く。ベータ機能のうち本計画が頼るものを小さな検証（スパイク）で確かめ、結果を記録する。

## タスク

### 1.1 リポジトリ

- [ ] `eigo/` で `git init`、GitHub の **public** リポジトリ（`github.com/mitakeig`）に接続。公開前に `.gitignore`（秘密情報・サーバー情報・runbook・dev-results を除外）が効いていることを `git status` で確認し、初回コミットに含めない
- [ ] `.gitignore`: `target/`, `node_modules/`, `.env*`（`.env.example` 除く）, `storage/`, `tmp/`, `backups/`
- [ ] `CLAUDE.md` 作成（skyers の作業ルールを踏襲: 「implement dev-plan-XX」の指示があるまで実装しない／1 Step ごとに結果ファイル `doc/dev-results/` を作成／個人情報ルール）

### 1.2 ツール導入（Windows / PowerShell）

- [ ] Rust 1.99 以上（rustup）、Node.js LTS、Git、Docker Desktop
- [ ] `laravel` CLI: `powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"`。`laravel --version` で Herd/Composer 版に隠れていないか確認
- [ ] `laravel new app-tmp --rust`（スターターキット: React）→ 動作確認後、本体を `eigo/` 直下（`sys/` 配下は作らず Laravel の標準配置に従う）に配置。クレート名は `eigo`（`Cargo.toml` の `[package] name`。ライブラリ名は常に `app`）
- [ ] `Cargo.toml` で `laravel-rust = "=0.3.0"`（現行。2026-12-08 公開、**1.0 ではなくベータ**）と **完全固定**。`Cargo.lock` もコミット
- [ ] 公式リポジトリの所在を確認（`laravel/rust` か `laravel/rust-framework`。D-9）し、変更履歴・Issue の参照先を `dev-results/01` に記録
- [ ] 新版が出ていないか `cargo search laravel-rust` / crates.io で確認し、採用版を結果ファイルに記録（版はこの時点のものを使う）

### 1.3 ローカル環境

- [ ] `deploy/compose.dev.yml`: `postgres:17`、`127.0.0.1:5432`、ボリューム `eigo-pg-dev`
- [ ] `.env.example`: `APP_ENV=local`, `DB_CONNECTION=postgres`, `DATABASE_URL`、`APP_KEY` は空（CLI が生成）
- [ ] `Makefile` か `justfile`（Git Bash 前提）: `db-up`, `migrate`(=`laravel migrate`), `dev`(=`laravel dev`), `test`(=`cargo test` + `npm run check`), `lint`(=`cargo fmt --check` + `cargo clippy --all-targets`), `build`
- [ ] `/up` ヘルスチェックが 200 を返す

### 1.4 ベータ機能の確認（スパイク。結果は `dev-results/01` に書く）

- [ ] 公式ドキュメントの routing / database / auth / scheduling / testing / deployment を読み、D-8 と下記を確認:
  - [ ] **本番ビルド**: `cargo build --release` が単一バイナリになるか。Inertia のビルド成果物（`public/build`）の配置と配信方法
  - [ ] **登録の無効化**: 標準の登録ルートを外せるか（Step 05）
  - [ ] **テスト**: `#[laravel::test]` で DB を使うテスト（`refresh_database`）が書けるか
  - [ ] **スケジューラ**: 日次タスクの書き方（Step 14 で使う。無ければ cron + CLI コマンドで代替）
  - [ ] **業務ロジックの置き場所**: 公式の `src/actions/` の役割と、公式が推奨するロジックの置き方（フレームワークの型を受け取るか）を確認。結論に従い、DB 読み書き・呼び出しの接着は `actions/` に置く（`src/learning/` は公式構成ではなく本計画の独自モジュール）
  - [ ] **CLI コマンド自作**: アカウント作成・問題取り込みの artisan 相当コマンドを `src/` に足せるか
- [ ] 確認できなかった機能は代替案（例: 自前 Axum ルートで補う）を `dev-results/01` に記す

### 1.5 CI（GitHub Actions）

- [ ] `ci.yml`: `cargo fmt --check` + `cargo clippy` + `cargo test`（PostgreSQL サービス）、`npm ci` + `npm run check` + `npm run build`
- [ ] Cargo のキャッシュを有効化（Rust のビルドは遅いため）

## 完了条件

- 新しい PC で clone → `make db-up && laravel migrate && laravel dev` で `http://127.0.0.1:8000` が開き、`/up` が 200
- 1.4 の各項目に「可／不可／代替案」が記録されている
- CI が緑
