//! Small ownership and moderator rules, called from controllers.

use iron::prelude::*;

use crate::models::{Comment, Story, User};

pub fn can_edit_story(user: &User, story: &Story) -> bool {
    user.is_admin || story.user_id == user.id.unwrap_or_default()
}

pub fn can_edit_comment(user: &User, comment: &Comment) -> bool {
    user.is_admin || comment.user_id == user.id.unwrap_or_default()
}

pub fn can_moderate(user: &User) -> bool {
    user.is_admin || user.is_moderator
}

pub fn require_moderator(user: &User) -> Result<()> {
    if can_moderate(user) {
        Ok(())
    } else {
        Err(Error::forbidden(
            "This page needs a moderator or admin account.",
        ))
    }
}
