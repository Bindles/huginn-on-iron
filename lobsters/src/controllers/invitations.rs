//! Invitation codes that a new user can enter at sign-up.

use std::collections::BTreeMap;

use iron::prelude::*;
use iron::time::time_ago_in_words;
use rand::Rng;
use serde_json::json;

use crate::auth;
use crate::models::{looks_like_email, Invitation, User};

pub struct InvitationsController {
    ctx: Context,
}

#[async_trait]
impl Controller for InvitationsController {
    iron::controller_context!();

    fn filters(&self) -> Vec<Filter> {
        vec![Filter::new("require_login")]
    }

    async fn run_filter(&mut self, name: &str) -> Result<()> {
        match name {
            "require_login" => auth::require_user(&mut self.ctx).await.map(|_| ()),
            _ => Ok(()),
        }
    }

    fn rescue_from(&mut self, error: &Error) -> Option<Response> {
        auth::rescue(&mut self.ctx, error.clone()).ok().flatten()
    }

    async fn index(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        self.assign_index(&user).await?;
        self.ctx.render_template("invitations/index")
    }

    async fn create(&mut self) -> Result<Response> {
        let user = auth::require_user(&mut self.ctx).await?;
        let fields = self.ctx.permit("invitation", &["email"])?;
        let email = fields.string("email").trim().to_lowercase();
        if !email.is_empty() && !looks_like_email(&email) {
            self.ctx
                .flash_mut()
                .alert("Enter a valid email or leave it blank.");
            return Ok(self.ctx.redirect_to("/invitations"));
        }
        let code = loop {
            let candidate = invitation_code();
            if Invitation::query(self.ctx.db())
                .where_eq("code", candidate.clone())
                .count()
                .await?
                == 0
            {
                break candidate;
            }
        };
        let mut invitation = Invitation {
            code,
            inviter_id: user.id.unwrap_or_default(),
            email: if email.is_empty() { None } else { Some(email) },
            created_at: iron::time::now_rfc3339(),
            ..Invitation::default()
        };
        invitation.save(self.ctx.db()).await?;
        self.ctx.flash_mut().notice("Invitation created.");
        Ok(self.ctx.redirect_to("/invitations"))
    }
}

impl InvitationsController {
    async fn assign_index(&mut self, user: &User) -> Result<()> {
        let db = self.ctx.db();
        let invitations = if user.is_admin {
            Invitation::query(db)
                .order_desc("created_at")
                .order_desc("id")
                .all()
                .await?
        } else {
            Invitation::query(db)
                .where_eq("inviter_id", user.id.unwrap_or_default())
                .order_desc("created_at")
                .order_desc("id")
                .all()
                .await?
        };
        let inviter_ids: Vec<i64> = invitations.iter().map(|row| row.inviter_id).collect();
        let inviters: BTreeMap<i64, User> = db.preload_belongs_to::<User>(&inviter_ids).await?;
        let rows: Vec<_> = invitations
            .iter()
            .map(|invitation| {
                let accepted = invitation.accepted_at.is_some();
                json!({
                    "id": invitation.id,
                    "code": invitation.code,
                    "email": invitation.email,
                    "accepted": accepted,
                    "accepted_label": if accepted { "Accepted" } else { "Open" },
                    "inviter": inviters.get(&invitation.inviter_id).map(|row| row.username.clone()).unwrap_or_else(|| "unknown".into()),
                    "created_ago": time_ago_in_words(&invitation.created_at),
                    "signup_path": format!("/signup?invite={}", invitation.code),
                })
            })
            .collect();
        self.ctx.assign("invitations", json!(rows));
        Ok(())
    }
}

fn invitation_code() -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    (0..10)
        .map(|_| ALPHABET[rng.gen_range(0..ALPHABET.len())] as char)
        .collect()
}
