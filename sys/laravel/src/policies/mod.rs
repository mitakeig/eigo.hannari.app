//! Authorization policies. A student may use only her own rows; anyone else's row looks like it
//! does not exist (404, never 403, so ids cannot be probed). The admin has no access to a student's
//! answer history here: the admin sees the weekly summary only (Step 13).

use laravel::auth::{Access, policy};

use crate::models::{Attempt, DailyProgress, ReviewItem, Setting, User};

fn own(user: &User, owner_id: u64) -> Access {
    if user.id == owner_id {
        Access::allow()
    } else {
        Access::deny_as_not_found()
    }
}

pub struct AttemptPolicy;

#[policy]
impl AttemptPolicy {
    pub fn view(user: &User, attempt: &Attempt) -> Access {
        own(user, attempt.user_id)
    }
}

pub struct ReviewItemPolicy;

#[policy]
impl ReviewItemPolicy {
    pub fn view(user: &User, item: &ReviewItem) -> Access {
        own(user, item.user_id)
    }
    pub fn update(user: &User, item: &ReviewItem) -> Access {
        own(user, item.user_id)
    }
}

pub struct SettingPolicy;

#[policy]
impl SettingPolicy {
    pub fn view(user: &User, setting: &Setting) -> Access {
        own(user, setting.user_id)
    }
    pub fn update(user: &User, setting: &Setting) -> Access {
        own(user, setting.user_id)
    }
}

pub struct DailyProgressPolicy;

#[policy]
impl DailyProgressPolicy {
    pub fn view(user: &User, progress: &DailyProgress) -> Access {
        own(user, progress.user_id)
    }
}
