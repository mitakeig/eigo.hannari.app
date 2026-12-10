# Step 03 — データベース

**フェーズ:** Phase 1　**依存:** 01

## ゴール

元仕様 §8 のスキーマをマイグレーションとモデルにし、トピックと開発用の架空データを入れられる。

## タスク

### 3.1 マイグレーション（`laravel migrate`。前進のみ。ファイルは `sys/laravel/database/migrations/*.rs`＝Rust のスキーマビルダー。SQL ファイルではない）

- [ ] `users`（標準テーブルに `role` = `student | admin`, `name` を追加／確認）
- [ ] `topics`（`id`, `name`, `sort_order`）
- [ ] `questions`（`topic_id`, `level`, `theme`, `stem`, `options` jsonb, `answer_index`, `explanation`, `source_url`, `status` = `draft | approved | retired`, `batch`, `external_id`, `created_at`）
  - [ ] CHECK: `answer_index` が `options` の範囲内、`options` は 4 件
  - [ ] UNIQUE(`batch`, `external_id`)（同じ JSON を再取り込みしても重複しない）
- [ ] `attempts`（`user_id`, `question_id`, `chosen_index`, `is_correct`, `mode` = `diagnostic | round | review | boss`, `answered_at`, `ms_taken`）。索引: (`user_id`, `answered_at`), (`user_id`, `question_id`)
- [ ] `review_items`（`user_id`, `question_id`, `step` 1〜4, `due_at`, `graduated_at`）。UNIQUE(`user_id`, `question_id`) where `graduated_at is null`
- [ ] `daily_progress`（`user_id`, `date`, `rounds_done`, `questions_done`, `correct_count`、主キー (`user_id`, `date`)）
- [ ] `settings`（`user_id`, `daily_goal_rounds` 3/5/10, `reminder_time` null 可, `exam_date` null 可, `target_level`）
- [ ] 習熟度・連続日数・タワーは **保存しない**（`attempts` から計算。元仕様 §8）

### 3.2 モデル（`#[model]`）

- [ ] 上記の各テーブルのモデルとリレーション、`approved()` スコープ
- [ ] 日付は **Asia/Tokyo の日付**で扱う（`daily_progress.date`、連続日数）。タイムゾーンを設定で固定

### 3.3 シード

- [ ] 本番にも入れる: 12 トピック（D-5）
- [ ] 開発のみ: 架空の生徒・管理者、各トピック数問、回答履歴（連続日数・復習の見本）。`APP_ENV` が production のときは実行を拒否

## 完了条件

- 空の DB から `laravel migrate` で全テーブルが作成され、DB テスト（`refresh_database`）で制約（4 択以外・範囲外 `answer_index`・重複取り込み）が拒否される
- 開発シード後、モデル経由で全テーブルを読める
