use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};

use crate::models::{Role, User};

/// Lets only users with `role` through. Everyone else gets a 404, so the existence of admin
/// pages is not revealed to the student. Put it after `Authenticate`.
#[middleware]
pub async fn require_role(auth: Auth<User>, request: Request, next: Next, role: Role) -> laravel::Result<Response> {
    let user = auth.user().await?;
    laravel::abort_unless(user.is_some_and(|user| user.role == role), 404)?;
    Ok(next.run(request).await)
}
