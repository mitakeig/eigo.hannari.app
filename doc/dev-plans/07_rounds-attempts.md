# Step 07 — ラウンド・回答・復習・診断

**フェーズ:** Phase 1　**依存:** 04, 05, 06

## ゴール

生徒が 5 問のラウンドを解き、回答が記録され、間違いが復習キューに入り、タワーの数字が計算される。学習ロジックは Step 04 のモジュールを呼ぶだけにする。

## API（D-1: 画面は Inertia、操作は JSON。すべて生徒本人のみ。ユーザー ID はリクエストで受け取らず、セッションから決める）

| メソッド | パス | 内容 |
|---|---|---|
| GET | `/api/today` | 今日のラウンド数・目標・連続日数・弱点・復習の件数 |
| POST | `/api/rounds` | ラウンド開始。5 問を返す（**正解は含めない**） |
| POST | `/api/attempts` | 回答の記録。正誤・正解・解説（ルールと例）を返す |
| GET | `/api/review/due` | 期限の来た復習項目 |
| POST | `/api/diagnostic` | 診断 30 問の開始 |
| GET | `/api/tower` | トピック別習熟度・建築中の階・4 週間の推移 |

## タスク

- [x] **正解を出題時に返さない**。回答後に初めて返す。ラウンドに含まれない問題への回答は拒否
- [x] `POST /api/rounds`: 状態を持つ（ラウンドの問題 ID 列をサーバー側に保存。再読み込みで同じ 5 問に復帰できる）
- [x] `POST /api/attempts`: `attempts` に保存 → 不正解なら復習項目の作成/リセット、復習モードで正解なら段階を進める → `daily_progress` を更新。**1 トランザクション**
- [x] JSON の POST は CSRF 検証の対象（不一致は 403 `TokenMismatch`、0.3.0 から）。`fetch` にトークンのヘッダーを付ける方法は `csrf.md` を確認して実装する
- [x] 同じ問題の二重送信（連打・再送）は冪等に（ラウンド内の同一問題は 1 回だけ記録）
- [x] ラウンド完了で `rounds_done` を加算（5 問すべて回答したときのみ）
- [x] 診断: 30 問を、全トピックから 2〜4 問で選定。完了時に初期の習熟度が出る（`mode = diagnostic` の回答を習熟度に含める）
- [x] `ms_taken` は記録するが、画面では速さを競わせない
- [x] 計算は `learning::*` を呼ぶ。ハンドラー内に学習ルールを書かない。DB の読み書きと詰め替えは公式の `sys/laravel/src/actions/` に置く（Step 01.4 の確認結果に従う）
- [x] テスト: 通しの 1 ラウンド（開始 → 5 回答 → 進捗・復習・習熟度の更新）、二重送信、他人のラウンド、`draft` の混入なし、問題不足時の縮退

## 完了条件

- `#[laravel::test]` の通しテストが通る（開始 → 全問回答 → `/api/today` と `/api/tower` の値が期待どおり）
- 不正解の問題が翌日に復習対象になり、1・3・7・14 日の間隔で再出題されることを日付固定のテストで確認

## 実装メモ（Step 07 での決定）

- 追加テーブル: `rounds`（`mode` = round / diagnostic、開始・完了時刻）、`round_questions`（問題 ID 列・位置・スロット）、`attempts.round_id`（`(round_id, question_id)` UNIQUE で二重記録を DB でも防ぐ）。未完了ラウンドは (user, mode) ごとに 1 つ（部分 UNIQUE）。`POST /api/rounds` は未完了があればそれを再開する
- 回答は `rounds` 行を `lock_for_update` してから処理（同時送信は順番待ち）。再送は最初の結果を `repeated: true` で返し、何も変更しない
- ラウンド内の復習スロットの回答は `mode = review`、診断は `diagnostic`、それ以外は `round`。復習項目の更新は `learning::review` の結果をそのまま保存
- 診断は `rounds_done`（目標・連続日数）に数えない。習熟度には含める
- `due_at` は期限日の 00:00 JST。直近出題（避ける対象）は直近 20 回答の問題
- 問題が 1 問も承認されていないとき、`POST /api/rounds` と `/api/diagnostic` は 409。管理者は `/api/*` を使えない（404）
- CSRF: `app.html` に `<meta name="csrf-token">`、`resources/js/lib/api.ts` が `X-CSRF-TOKEN` を付けて `fetch`（Step 08 の画面から使う）
