use std::path::PathBuf;

use laravel::console::{Console, command};

use crate::actions::import::{self, OnExisting};

/// Import a question file (spec §7 JSON) as drafts. Nothing is approved: the admin reviews and
/// approves in the admin screen. Existing questions (same batch and id) are left as they are
/// unless `--update` is given, and then only drafts change.
#[command("questions:import")]
pub async fn questions_import(
    /// Path of the JSON file.
    file: PathBuf,
    /// Update existing draft questions whose content differs (default: skip them).
    #[arg(long)]
    update: bool,
    /// Only validate and show what would happen; save nothing.
    #[arg(long)]
    dry_run: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let json = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) => {
            console.error(format!("Cannot read {}: {error}", file.display()));
            return Ok(1);
        }
    };

    let preview = import::preview(&json).await?;
    for issue in &preview.issues {
        console.error(format!("ERROR   {issue}"));
    }
    for warning in &preview.warnings {
        console.warn(format!("WARNING {} · {}", warning.question, warning.message));
    }
    if !preview.importable {
        console.error(format!(
            "Refused: {} problem(s). Nothing was saved.",
            preview.issues.len()
        ));
        return Ok(1);
    }

    console.info(format!(
        "{}: {} question(s): {} new, {} unchanged, {} differ from what is saved.",
        preview.batch.as_deref().unwrap_or("?"),
        preview.total,
        preview.new_count,
        preview.unchanged_count,
        preview.existing_changes.len()
    ));
    for change in &preview.existing_changes {
        console.info(format!(
            "  {} differs in {} ({})",
            change.external_id,
            change.changed_fields.join(", "),
            if change.can_update {
                "draft"
            } else {
                "approved/retired: protected"
            }
        ));
    }
    if dry_run {
        console.info("Dry run: nothing was saved.");
        return Ok(0);
    }

    let mode = if update { OnExisting::Update } else { OnExisting::Skip };
    match import::commit(&json, mode).await? {
        Ok(report) => {
            console.success(format!(
                "Saved as drafts: {} created, {} updated, {} unchanged, {} skipped, {} protected.",
                report.created, report.updated, report.unchanged, report.skipped, report.protected
            ));
            Ok(0)
        }
        Err(issues) => {
            console.error(format!("Refused: {} problem(s).", issues.len()));
            Ok(1)
        }
    }
}
