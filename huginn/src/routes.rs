//! Routes, with the corrections the API probe proved.

use iron::prelude::*;

use crate::controllers::{
    AgentLogsController, AgentsController, EventsController, LinksController, ScenariosController,
    SessionsController,
};

pub fn draw(app: &mut Application) {
    app.routes().root::<AgentsController>("index");
    app.routes().resources::<AgentsController>("agents");
    app.routes()
        .post::<AgentsController>("/agents/:id/run", "run");
    app.routes()
        .post::<AgentsController>("/agents/:id/toggle", "toggle");

    app.routes()
        .resources_only::<EventsController>("events", &["index", "show", "destroy"]);
    app.routes()
        .resources_only::<AgentLogsController>("logs", &["index"]);
    app.routes().resources::<LinksController>("links");
    app.routes().resources::<ScenariosController>("scenarios");
    app.routes()
        .post::<ScenariosController>("/scenarios/:id/run", "run");
    app.routes()
        .resources_only::<SessionsController>("sessions", &["new", "create"]);
    // A plain HTML form cannot send DELETE, and the resource's destroy path
    // would need an id the session does not have. The layout posts here with
    // the method override.
    app.routes()
        .post::<SessionsController>("/sessions/sign_out", "destroy");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutations_are_post_routes() {
        let mut app = Application::new("huginn");
        draw(&mut app);
        let table = app.route_table();
        let listing = table.listing();
        for (method, path) in [
            ("POST", "/agents/:id/run"),
            ("POST", "/agents/:id/toggle"),
            ("POST", "/scenarios/:id/run"),
        ] {
            assert!(
                listing
                    .iter()
                    .any(|(_, listed_method, listed_path)| listed_method == method
                        && listed_path == path),
                "missing {method} {path}"
            );
        }
        assert_eq!(table.path_for("agent", 3).unwrap(), "/agents/3");
        assert_eq!(table.path_for("agents", 0).unwrap(), "/agents");
    }
}
