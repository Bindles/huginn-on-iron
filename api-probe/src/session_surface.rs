//! The session and flash calls the auth, cart and checkout specs make.
//! Compile-only: it is never invoked, so it cannot disturb a request's
//! session cookie.

use iron::prelude::*;

pub fn session_surface(ctx: &mut Context) -> Result<()> {
    let session = ctx.session_mut();
    let _id = session.id();
    let _new = session.is_new();
    let _destroyed = session.is_destroyed();
    session.set("user_id", "1");
    let _user: Option<&str> = session.get("user_id");
    let _present = session.contains("user_id");
    let _removed = session.remove("user_id");
    session.clear();
    session.regenerate();
    let _token = session.csrf_token();
    session.flash_mut().notice("Saved.");
    session.flash_mut().alert("That did not work.");
    let _notice = session.flash().get("notice");
    let _taken = session.flash_mut().take("alert");
    session.destroy();

    ctx.flash_mut().notice("Saved.");
    ctx.flash_mut().alert("That did not work.");
    let _notice = ctx.flash().get("notice");
    let _token = ctx.csrf_token();
    ctx.verify_csrf()?;
    Ok(())
}
