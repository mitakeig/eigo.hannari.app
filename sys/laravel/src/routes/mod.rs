// No `api.rs`: routes in an `api` file are stateless (no session), but this app's JSON endpoints
// (Step 07) need the signed-in user. They live in `web.rs` under `/api`, with session and CSRF.
pub mod web;
