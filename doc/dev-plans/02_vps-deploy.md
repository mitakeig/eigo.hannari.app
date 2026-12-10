# Step 02 — VPS・ドメイン・空アプリの公開

**フェーズ:** Phase 0　**依存:** 01

## ゴール

`https://eigo.hannari.app` で、ログイン画面だけの空アプリが HTTPS で公開される。以後の Step は完了ごとに同じ経路で本番へ反映できる。

## タスク

### 2.1 Dockerfile（公式に Docker の記載なし。D-8。ただし本番ビルドは確認済み）

確認済みの事実（Step 01）: `cargo build --release` で単一バイナリ（マイグレーション内蔵）。実行ディレクトリに `sys/laravel/public/`（`npm run build` の `sys/laravel/public/build/`）・`sys/laravel/resources/views/`・`sys/laravel/storage/` が必要（`APP_BASE_PATH` で場所を指定可）。コンテナでは `SERVER_HOST=0.0.0.0` `SERVER_PORT=8000`。リバースプロキシ配下では `trust_proxies` を設定（`sys/laravel/src/app.rs`）。マイグレーションは `./eigo migrate --force`。`APP_KEY` は `./eigo key:generate --show`。

- [x] `sys/deploy/Dockerfile` マルチステージ: ① `node` で `npm ci && npm run build` → ② `rust:1.100` で `cargo build --release`（BuildKit のキャッシュマウントで依存をキャッシュ）→ ③ `debian:bookworm-slim`（バイナリ + `sys/laravel/public/build` + `sys/laravel/resources/views`）。非 root で実行
- [x] `.dockerignore`（ビルドコンテキストは `sys/laravel`。`sys/deploy/Dockerfile.dockerignore`）: `target/`, `node_modules/`, `.env*`, `storage/`
- [x] 本番で `APP_ENV=production`, `APP_DEBUG=false`。`APP_KEY` は VPS の `.env` にのみ置く
- [x] ヘルスチェック: `/up`

### 2.2 本番構成（skyers と同じ流儀）

- [x] `sys/deploy/compose.prod.yml`: `app` + `postgres:17`（外部非公開、名前付きボリューム）、Traefik ラベル（`eigo.hannari.app`、Let's Encrypt）。VPS の `~/traefik/hannari.app/eigo/compose.yml` に置く
- [x] `sys/deploy/deploy.sh <tag>`: `docker load` 済みイメージで起動 → **マイグレーション実行（コンテナ内で `eigo migrate --force`）** → ヘルスチェック → 失敗時は直前のタグへロールバック
- [x] `sys/deploy/.env.example`（値は書かない）
- [ ] (保留: Cloudflare の操作はユーザー対応。手順は `doc/runbook/deploy.md` A-2) Cloudflare: `eigo` の DNS レコード（Proxied）。skyers で使ったゾーン設定を流用
- [x] 配布手順（手順書とローカル検証は完了。VPS での実行は保留）: PC で `docker build` → `docker save | ssh <vps> docker load` → VPS で `deploy.sh <tag>`（GitHub に VPS の鍵を置かない）

### 2.3 runbook

- [x] `doc/runbook/deploy.md`（初回構築・通常デプロイ・ロールバック）。skyers の `deploy.md` を雛形にする

## 実装メモ

- ビルド: `cd sys && make image IMAGE_TAG=<40 文字の sha>`（コンテキストは `sys/laravel`）。ローカル確認は `make image-run`。
- `src/app.rs` で `trust_proxies`（プライベート IP 帯）を設定。Cloudflare → Traefik の 2 段のため、クライアント IP は Cloudflare のエッジ IP になる（ログイン試行制限は「名前 + IP」なので影響は小さい。正確な IP が必要になったら Cloudflare の IP 帯を追加する）。
- 本番の `APP_URL` のホストだけを受け付ける（Trusted Hosts）。`https` なのでセッション Cookie は自動で Secure。

## 完了条件

- `https://eigo.hannari.app/up` が 200、証明書が有効 **（保留: VPS・Cloudflare の操作後）**
- イメージの再配布 → 反映 → ロールバックを 1 回ずつ確認 **（ローカルでは完了。VPS では保留）**
- Postgres のポートが外部から閉じている **（保留）**
