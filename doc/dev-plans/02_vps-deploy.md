# Step 02 — VPS・ドメイン・空アプリの公開

**フェーズ:** Phase 0　**依存:** 01

## ゴール

`https://eigo.hannari.app` で、ログイン画面だけの空アプリが HTTPS で公開される。以後の Step は完了ごとに同じ経路で本番へ反映できる。

## タスク

### 2.1 Dockerfile（公式に Docker の記載なし。D-8。ただし本番ビルドは確認済み）

確認済みの事実（Step 01）: `cargo build --release` で単一バイナリ（マイグレーション内蔵）。実行ディレクトリに `sys/laravel/public/`（`npm run build` の `sys/laravel/public/build/`）・`sys/laravel/resources/views/`・`sys/laravel/storage/` が必要（`APP_BASE_PATH` で場所を指定可）。コンテナでは `SERVER_HOST=0.0.0.0` `SERVER_PORT=8000`。リバースプロキシ配下では `trust_proxies` を設定（`sys/laravel/src/app.rs`）。マイグレーションは `./eigo migrate --force`。`APP_KEY` は `./eigo key:generate --show`。

- [ ] `sys/deploy/Dockerfile` マルチステージ: ① `node` で `npm ci && npm run build` → ② `rust:1.99` で `cargo build --release`（`cargo-chef` か BuildKit キャッシュで依存をキャッシュ）→ ③ `debian:bookworm-slim`（バイナリ + `sys/laravel/public/build` + `sys/laravel/resources/views`）。非 root で実行
- [ ] `.dockerignore`: `target/`, `node_modules/`, `.env*`
- [ ] 本番で `APP_ENV=production`, `APP_DEBUG=false`。`APP_KEY` は VPS の `.env` にのみ置く
- [ ] ヘルスチェック: `/up`

### 2.2 本番構成（skyers と同じ流儀）

- [ ] `sys/deploy/compose.prod.yml`: `app` + `postgres:17`（外部非公開、名前付きボリューム）、Traefik ラベル（`eigo.hannari.app`、Let's Encrypt）。VPS の `~/traefik/hannari.app/eigo/compose.yml` に置く
- [ ] `sys/deploy/deploy.sh <tag>`: `docker load` 済みイメージで起動 → **マイグレーション実行（コンテナ内で `eigo migrate --force`）** → ヘルスチェック → 失敗時は直前のタグへロールバック
- [ ] `sys/deploy/.env.example`（値は書かない）
- [ ] Cloudflare: `eigo` の DNS レコード（Proxied）。skyers で使ったゾーン設定を流用
- [ ] 配布手順: PC で `docker build` → `docker save | ssh <vps> docker load` → VPS で `deploy.sh <tag>`（GitHub に VPS の鍵を置かない）

### 2.3 runbook

- [ ] `doc/runbook/deploy.md`（初回構築・通常デプロイ・ロールバック）。skyers の `deploy.md` を雛形にする

## 完了条件

- `https://eigo.hannari.app/up` が 200、証明書が有効
- イメージの再配布 → 反映 → 意図的な失敗でのロールバックを 1 回ずつ確認
- Postgres のポートが外部から閉じている
