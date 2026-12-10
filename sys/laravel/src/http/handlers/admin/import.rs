use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::import::{self, OnExisting};
use crate::http::handlers::admin::questions;

pub async fn show() -> Page {
    inertia::render("admin/Import", props! {})
}

#[laravel::input]
#[validate(anyone)]
pub struct PreviewForm {
    #[validate(required)]
    json: String,
}

/// Validates the pasted file and shows what an import would do. Saves nothing.
pub async fn preview(Valid(form): Valid<PreviewForm>) -> laravel::Result<Page> {
    let preview = import::preview(&form.json).await?;
    Ok(inertia::render(
        "admin/ImportPreview",
        props! { "preview" => &preview, "json" => &form.json },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct CommitForm {
    #[validate(required)]
    json: String,
    /// `skip` (default) or `update`.
    #[serde(default)]
    on_existing: String,
}

/// Saves the file as drafts. The file is validated again, so skipping the preview is harmless.
pub async fn commit(Valid(form): Valid<CommitForm>) -> laravel::Result<Redirect> {
    let mode = OnExisting::parse(&form.on_existing);
    match import::commit(&form.json, mode).await? {
        Err(issues) => {
            let first = issues.first().map(ToString::to_string).unwrap_or_default();
            invalid!(json => format!("The file has {} problem(s), e.g. {first}. Nothing was saved.", issues.len()));
        }
        Ok(report) => {
            let message = format!(
                "Saved as drafts: {} new, {} updated, {} unchanged, {} skipped, {} protected.",
                report.created, report.updated, report.unchanged, report.skipped, report.protected
            );
            Ok(Redirect::to(questions::INDEX_PATH).with("status", message))
        }
    }
}
