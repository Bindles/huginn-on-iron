# API probe: what the specs claim vs what iron has

`api-probe/` is a reference crate that compiles and runs the Rust API surface
the three port specs rely on. It is deliberately not an app: it combines the
spec models, uses SQLite and memory adapters, has no network adapters, no binary
and no deployment. Its [README](../../api-probe/README.md) explains how to use
it as an iron reference.

Last checked on 2026-12-09:

```sh
cargo fmt --manifest-path api-probe/Cargo.toml --check   # clean
cargo clippy --manifest-path api-probe/Cargo.toml --all-targets -- -D warnings  # clean
cargo test --manifest-path api-probe/Cargo.toml             # 17 passed
```

The compile covers the Rust signatures: 31 model tables plus the storage
attachment table, one migration with every schema operation, every route shape,
the query/association suite, the controller trait and context, and the jobs,
mail, cable and storage crates. The tests cover what a compile cannot see:
route methods and paths, `page()` offsets, `update_columns` argument shape,
transaction rollback, a create → update → destroy round trip through CSRF and
filters, a request through router → controller → ORM → template, schema/model
column agreement, one page exercising the helper set the probe page names
(forms, partials, URLs, formatting and flash; asset and translation helpers are
not covered), the layer-5 crates at runtime, the persistent job queue's
registration path, and the `deliver_later` adapter limit.

The probe compiles the **corrected** shapes. Where a snippet in the specs does
not compile or lands on a different path, it is listed below with the exact
replacement. The specs themselves have not been rewritten; this file is the
diff to apply before app code.

## Claims that are wrong

### 1. `member_route` and `collection_route` register GET only

```rust
// vendor/iron/crates/iron/src/router.rs:1175, 1205
pub fn member_route<C: Controller>(&mut self, resource: &str, path: &str, action: &str) -> &mut Self
// GET /{resource}/:id/{path}

pub fn collection_route<C: Controller>(&mut self, resource: &str, path: &str, action: &str) -> &mut Self
// GET /{resource}/{path}
```

Neither takes a method. A vote, a flag, a cart mutation, a checkout step or an
agent run registered with them is a **GET**, and Lobsters' own prose is then
wrong:

> Votes and flags are `member_route`s on POST (forms with `button_to`), not GET
> — `lobsters.md:106`

They are GETs. `button_to` defaults to POST, so the form would 405 against the
route the spec draws.

Affected:

| Spec | Lines | Routes that must be POST |
|---|---|---|
| `lobsters.md` | 76–80 | `upvote`, `unvote`, `flag`, `save`, `unsave` on stories |
| `lobsters.md` | 83–85 | `upvote`, `unvote`, `flag` on comments |
| `solidus.md` | 88–92 | cart `add`, `remove`, `promo`, `promo_remove` |
| `solidus.md` | 96–100 | checkout `address`, `delivery`, `payment`, `confirm`, `complete` |
| `huginn.md` | 88–94 | agent `run`, `toggle`, scenario `run` |

Replacement, e.g. Lobsters:

```rust
app.routes().post::<StoriesController>("/stories/:id/upvote", "upvote");
app.routes().post::<StoriesController>("/stories/:id/unvote", "unvote");
app.routes().post::<StoriesController>("/stories/:id/flag", "flag");
app.routes().post::<StoriesController>("/stories/:id/save", "save");
app.routes().post::<StoriesController>("/stories/:id/unsave", "unsave");

app.routes().post::<CommentsController>("/comments/:id/upvote", "upvote");
app.routes().post::<CommentsController>("/comments/:id/unvote", "unvote");
app.routes().post::<CommentsController>("/comments/:id/flag", "flag");
```

`post` also exists in `put`, `patch` and `delete` forms
(`router.rs:918–963`). None of them creates a URL helper, so a view that used
`urls.upvote_story` must use a literal path or an assigned string instead.
`member_route` remains the right call for a **GET** member view such as the
spec's `flag` page, if there is one.

### 2. Route closures return `()`, not `&mut Router`

```rust
pub fn scope<F>(&mut self, path: &str, body: F) -> &mut Self
where F: FnOnce(&mut Router)
```

The same `FnOnce(&mut Router)` bound applies to `namespace`, `shallow` and
`constrain`. These spec lines do not compile:

```rust
// lobsters.md:87
app.routes().namespace("s", |s| s.resources_only::<StoriesController>("stories", &["show"]));

// lobsters.md:93
app.routes().namespace("moderator", |m| m.resources_only::<ModerationsController>("moderations", &["index", "update"]));
```

The closure returns `&mut Router`; the bound expects `()`. Use a block whose
last statement ends in a semicolon:

```rust
app.routes().namespace("s", |s| {
    s.resources_only::<StoriesController>("stories", &["show"]);
});
```

The multi-line `namespace("admin", |admin| { ... })` in `solidus.md` is already
in that shape and compiles.

### 3. There is no singular `resource`, and `resources_only` always adds `:id`

`resources_only("cart", &["show"])` registers `GET /cart/:id`, not `GET /cart`.
Every RESTful action is built from `base = /{name}` and `member = {base}/:id`
(`router.rs:1114–1160`), and only `index`/`new`/`create` use `base`. There is no
`resource` (singular) method in the DSL.

So the Solidus cart block (`solidus.md:87–92`) actually produces:

```text
GET  /cart/:id
GET  /cart/:id/add
GET  /cart/:id/remove
GET  /cart/:id/promo
GET  /cart/:id/promo_remove
```

and the checkout block (`solidus.md:95–100`) produces:

```text
GET  /checkout/:id
GET  /checkout/:id/address
GET  /checkout/:id/delivery
GET  /checkout/:id/payment
GET  /checkout/:id/confirm
GET  /checkout/complete        <- collection_route appends its path
```

Both the path and the method differ from the prose: the cart is found by
`session_token`, and `complete` is a POST. Two honest fixes:

**Session-scoped, no id in the URL** (matches the prose; no router helpers):

```rust
app.routes().get::<CartController>("/cart", "show");
app.routes().post::<CartController>("/cart/add", "add");
app.routes().post::<CartController>("/cart/remove", "remove");
app.routes().post::<CartController>("/cart/promo", "apply_promotion");
app.routes().post::<CartController>("/cart/promo_remove", "remove_promotion");

app.routes().get::<CheckoutController>("/checkout", "show");
app.routes().post::<CheckoutController>("/checkout/address", "address");
app.routes().post::<CheckoutController>("/checkout/delivery", "delivery");
app.routes().post::<CheckoutController>("/checkout/payment", "payment");
app.routes().post::<CheckoutController>("/checkout/confirm", "confirm");
app.routes().post::<CheckoutController>("/checkout/complete", "complete");
```

`urls.checkout` and friends do not exist in this shape; assign the strings in
the controller, or write the action paths in the templates.

**Order-id in the URL** (keeps `resources_only` and `urls.checkout`):

```rust
app.routes().resources_only::<CheckoutController>("checkout", &["show"]); // GET /checkout/:id
app.routes().post::<CheckoutController>("/checkout/:id/address", "address");
// ...
app.routes().post::<CheckoutController>("/checkout/:id/complete", "complete");
```

The session token then only finds the order for a guest; the id is still in the
path. Either choice is coherent; the spec currently claims both.

`line_items` (`solidus.md:90`) is fine as written: `resources_only` gives
`/line_items/:id` for `update` and `destroy`, plus the POST method-override
route that HTML forms need.

### 4. Lobsters' `/s/:short_id` is not what `namespace("s")` builds

```text
namespace("s") + resources_only("stories", ["show"])
=> GET /s/stories/:id, helper s_story
```

not `/s/:short_id`, and not `urls.story`. The namespace prefixes the resource
name; it cannot remove the `stories` segment or rename `:id` to `:short_id`.

Replacement:

```rust
app.routes().get::<StoriesController>("/s/:short_id", "show_short");
```

`show_short` must be a branch in `Controller::action` (see item 6) and read
`self.ctx.params.string("short_id")`; `ctx.id()` only looks for `id`. The CRUD
`resources` mount still supplies `urls.story`/`urls.new_story` for the form
paths.

### 5. `collection_route("search", "index", "index")` is `/search/index`

```rust
collection_route(resource, path, action) => GET /{resource}/{path}
```

so `lobsters.md:92` produces `/search/index` (helper `index_search`), not
`/search`. Use:

```rust
app.routes().get::<SearchesController>("/search", "index");
```

Again, a plain `get` has no URL helper.

### 6. Custom actions are `Controller::action` branches, not trait methods

The trait has the seven REST actions plus

```rust
async fn action(&mut self, name: &str) -> Result<Response>;
```

There is no extension point that lets you write `async fn hottest` or
`async fn upvote` in the `impl Controller` block; rustc rejects it with
`E0407: method is not a member of trait Controller` (the probe hit this with
an initial `helpers` method). Every custom action the specs name — `hottest`,
`newest`, `recent`, `upvote`, `unvote`, `flag`, `save`, `unsave`, `search`, `add`, `remove`, `apply_promotion`, `remove_promotion`, `address`,
`delivery`, `payment`, `confirm`, `complete`, `run`, `toggle` — must be a match
arm in `action`.

`root::<StoriesController>("hottest")` (`lobsters.md:71`) also has a rendering
consequence: `ctx.render()` derives the view from the **action name**, so it
looks for `views/stories/hottest.html.erb`, not `stories/index.html.erb`. The
probe's first root request returned a 500 for exactly that reason. Either:

```rust
async fn action(&mut self, name: &str) -> Result<Response> {
    match name {
        "hottest" => self.index().await,
        other => Err(self.unimplemented(other)),
    }
}
```

and have `index` call `self.ctx.render_template("stories/index")` instead of
`self.ctx.render()`, or add a `stories/hottest` view (and keep the shared index
view for `/stories`). The probe uses the explicit-template fix; `GET /` renders
`<h1>Stories</h1>`.

### 7. `Tracked::update_columns` takes a JSON map, not a column list

```rust
// vendor/iron/crates/iron/src/orm/dirty.rs:472
pub async fn update_columns(
    &mut self,
    db: &Database,
    columns: serde_json::Map<String, serde_json::Value>,
) -> Result<()>
```

`huginn.md:120` has `tracked.update_columns(&db, &["next_run_at"]).await?`,
which is a type error. Replacement:

```rust
let mut columns = serde_json::Map::new();
columns.insert("next_run_at".into(), serde_json::json!(next_run_at));
tracked.update_columns(&db, columns).await?;
```

The map is the only way to write several columns atomically; `id` is refused
and an empty map is a no-op.

### 8. `deliver_later` cannot use the persistent `FileAdapter`

`Mailer::deliver_later` enqueues a `DeliverLater` job with
`queue.enqueue(...)`. `DeliverLater` is deliberately **not** a `JobCodec`
(`iron-mail/src/later.rs:10–16`), and `FileAdapter::enqueue` refuses a
non-serialised job:

```text
this adapter persists only serialised jobs; use Queue::enqueue_serialized
```

`MemoryAdapter`/`InlineAdapter` accept it; a `FileAdapter` rejects it. The probe
asserts the error. This contradicts:

- `solidus.md:127` — “`deliver_later` when `iron-jobs` is configured”;
- `solidus.md:176` — “`deliver_later` in production, inline in tests”;
- any reading of `huginn.md:134` where the same persistent queue also carries
  mail.

Fix: send inline (`mailer.deliver(...)`) in the request, or define an app-level
`JobCodec` that stores the mailer action + arguments + transport name and
re-renders on the worker. A `DeliverLater` on a `MemoryAdapter` is in-process
only and dies with the process, so it is not a production queue.

### 9. A persistent queue needs `enqueue_serialized` and `register`, not `enqueue`

`FileAdapter::enqueue` only accepts a value the adapter can hold in memory; it
returns:

```text
this adapter persists only serialised jobs; use Queue::enqueue_serialized
```

(`iron-jobs/src/file.rs:324–328`). The probe asserts that `queue.enqueue(...)`
fails on a `FileAdapter`. So `huginn.md:121`'s `queue.enqueue(RunAgentJob { ... })`
is a runtime error when the scheduler uses the persistent adapter the same spec
names at `huginn.md:134`.

`enqueue_serialized` writes the payload, but `perform_all` still needs the
decoder, which is registered separately:

```rust
let file = FileAdapter::open("tmp/scheduler.json")?;
file.register::<RunAgentJob>();          // required before perform_all
let queue = Queue::new(file);
queue.enqueue_serialized(RunAgentJob { agent_id: id })?;
let outcomes = queue.perform_all("agents").await; // one per queued job
```

Without `register`, a serialised job has no decoder and cannot run. The probe's
`the_persistent_job_queue_registers_and_runs` test covers the full path
(register → serialised enqueue → decode → perform) and the rejection of the
plain `enqueue`. The queue string must also match: `perform_all("default")`
will not run a job whose `Job::queue()` is `"agents"`; pick one name in the
scheduler.

### 10. Huginn's `type` column cannot be a derived model field

Bare `type` is a Rust keyword. A raw `r#type` field is legal, but
`#[derive(Model)]` reads the field identifier directly
(`iron-derive/src/lib.rs:96–106`) and has no column-rename attribute, so a raw
field would carry an awkward name into the row. `huginn.md:55`'s `agents.type`
should therefore be renamed to `kind` in the schema and model (the probe does
this, matching the `#[serde(tag = "kind")]` enum in the same spec), or the
`Model` impl should be written by hand to keep the SQL name `type`.

### 11. `big_integer` is not a `TableBuilder` method

The README table used to list `big_integer`; it now says `bigint` (the table is
one of the corrections applied to the specs). The method is `bigint`:

```rust
table.bigint("price_cents");
```

There is no `big_integer` and no `decimal` method on `TableBuilder`
(`migrations.rs:650` is `bigint`). The specs already avoid decimals by using
integer cents; the README table just names the wrong method. `string` also
requires its maximum (`string(name, max)`), and `timestamps()` is the
non-nullable pair while `timestamp(name)` is nullable.

### 12. Smaller shape corrections

| Claim | Actual | Fix |
|---|---|---|
| `QueryBuilder::or` | returns `Result<Self>` (`query.rs:320`) | `let q = a.or(b)?;` |
| `Model::table_name()` | returns `String`, schema calls take `&str` | `schema.create_table(&Story::table_name(), ...)` or use literals |
| `RouteTable::path_for(helper, id)` | fills only `:id` | nested routes: `path_with("story_comments", &[("story_id", "7")])` |
| `save_with_nested(parent, children)` | `children: Vec<Json>`, as returned by `Params::nested_rows` | pass `fields.nested_rows(...)` directly; do not deserialize to `Vec<Comment>` first |
| `number_to_currency(1234.5)` | takes a float in **units**, not cents | divide cents by `100.0`, or keep Solidus' `Money::format` |
| Mailer template path (`solidus.md` views list) | `views/<mailer_name>/<action>.text.erb`; the default mailer name comes from the type, so `OrderConfirmation#order_confirmation` looks for `views/order_confirmation/order_confirmation.text.erb` | put the files there, or override `fn mailer_name() -> String { "mailer".into() }` for `views/mailer/order_confirmation.*` (the probe does this) |
| Huginn scheduler `perform_all("default")` | runs jobs whose `Job::queue()` is `"default"` | make `RunAgentJob::queue()` match the worker string; the probe uses `"agents"` for both |
| `Tracked::load::<Agent>(&db, id)` (`huginn.md:118`) | `load` takes no generic arguments; the type parameter belongs on `Tracked` (`E0107`) | `Tracked::<Agent>::load(&db, id)` |
| `form_tag(path, method, class)` | second argument is the HTTP method; an unknown method returns `None` and the engine reports “unknown helper” | `form_tag("/posts", "post")`, not a model name |

## Claims that checked out

These are in `api-probe` and compile and/or run:

- **Models and schema.** `#[derive(Model)]` with `Option<i64>`, `String`,
  `Option<String>`, `i64`, `f64`, `bool`, `serde_json::Value`, timestamps;
  `Model::table_name()` plurals (`stories`, `saved_stories`,
  `variant_option_values`, `runs`, `agent_logs`); `string(name, max)`, `text`,
  `integer`, `bigint`, `float`, `boolean`, `json`, `references`, `timestamps`,
  `timestamp`; `create_table`, `drop_table`, `add_column`, `change_column`,
  `rename_column`, `remove_column`, `add_index`, `add_unique_index`;
  `Migration::new(version, name, fn)`, `Schema::operations`, `Database::migrate`
  and `Application::add_migrations`/`migrate`; the storage attachment migration;
  a test that every `Model::COLUMNS` name exists in the migration table.
- **Queries.** Every `where_*` in the README, `or` (with `?`), `joins`,
  `order_asc`/`order_desc`, `limit`/`offset`, `page(2, 25)` (offset 25, limit
  25), `find_by`, `find_or_create_by(column, value, closure)`, `count`,
  `exists`, `count_and_all`, `pluck`, `sum`, `average`, `minimum`, `maximum`,
  `group_by`/`having`/`counts`, `delete_all`, `update_all`.
- **Associations and writes.** `has_many`, `has_many_where`,
  `has_many_where_eq`, `has_one`, `belongs_to(Some(id))`, `has_many_count`,
  `has_many_dependent`, `has_many_through::<Through, Target>(join_key, id,
  target_key)`, `has_and_belongs_to_many::<Target>(join_table, parent_key, id,
  target_key)`, `preload`, `preload_belongs_to`, `preload_through`,
  `preload_through_where`, `preload_nested`; `save_with_nested` with
  `Vec<Json>`; `Database::transaction` (closure receives a `Database` by
  value; rollback verified).
- **Dirty tracking.** `Tracked::load`, `model`/`model_mut`, `changed`,
  `changes`, `saved_changes`, `update_columns(map)`, `save`,
  `reload(Reload::DiscardChanges)` and `reload(Reload::KeepChanges)`.
- **Controllers.** `#[async_trait] impl Controller`, `iron::controller_context!()`
  (field `ctx`), `filters()` + `run_filter`, `Filter::new(...).only/.except`,
  `rescue_from`, the seven REST actions, `action(name)` for custom actions,
  `unimplemented`, `ctx.id()`, `ctx.params` (`require`/`nested`/`dig`/`i64`/`bool`),
  `ctx.permit`, `Params::nested_rows`, `Validation::presence`/`length_max`/
  `confirmation`, `assign`/`assign_json`, `render`/`render_template`, `redirect_to` (returns
  `Response`, not `Result`), `flash_mut().notice`, `session_mut`,
  `request().is_multipart()`, `multipart()`, `form.file`/`form.text`,
  `routes().path_for`, `db()`, `set_status`; `session()`/`session_mut()` with
  `id`/`is_new`/`is_destroyed`/`set`/`get`/`contains`/`remove`/`clear`/
  `regenerate`/`destroy`; `flash()`/`flash_mut()` with `notice`/`alert`/`get`/
  `take`; `csrf_token`/`verify_csrf`; the layout's `flash.notice`/`flash.alert`.
- **Router.** `root`, `resources`, `resources_only`, `resources_except`,
  `resources_with_defaults`, `get_with_defaults`, `get`/`post`/`put`/`patch`/
  `delete`, `member_route`, `collection_route`, `nested_resources`,
  `namespace`, `scope`, `shallow`, `constrain(Constraint::Integer)`, and the
  generated helpers (`story`, `new_story`, `edit_story`, `flag_story`,
  `newest_stories`, `story_comments`, `admin_products`, `add_cart`/
  `remove_cart`). `RouteTable::routes`, `Route { method, pattern, action }`,
  `path_for`, `path_with`.
- **Application and config.** `Application::with_config`/`from_env`/
  `from_services`, `AppServices::new`, `Config` builders (`with_environment`,
  `with_views`, `with_public`, `with_storage_path`, `with_database`,
  `with_sqlite_database`, `with_in_memory_database`, `with_layout`,
  `with_max_body_bytes`, `with_secure_cookies`), `Application::call`,
  `route_table`, `migrate`.
- **Layer 5.** `Job`, `JobCodec`, `Queue` (`enqueue`, `enqueue_serialized`,
  `perform_one`, `perform_all`), `MemoryAdapter`, `FileAdapter::open`;
  `Mailer` (text/html/headers/assigns, template path
  `views/<mailer_name>/<action>.text.erb`), `deliver`, `deliver_later`,
  `TestTransport::deliveries`, `SmtpTransport` (`with_credentials`, `starttls`,
  `implicit_tls`); `iron_cable::Channel` (`stream`/`subscribed`/`received`/
  `unsubscribed`), `Server::new().authenticate(...).with_bus(FileBus)`,
  `channel`, `broadcast`; `DiskService::new`, `MemoryService::new`, `Blob::new`,
  `upload`/`download`/`exists`/`delete`/`variant`, `Transformer`,
  `attachments::migration`/`attach_one`/`one`/`detach`.
- **Views.** `content_for` + `yield :head`, `form_with` and
  `form_with_resource` + `fields_for`, the builder's
  `label`/`text_field`/`text_area`/`check_box`/`submit`,
  `form_tag`/`form_end`, `button_to` (with `_method` override), the builder's
  `select` and `file_field`, `pluralize`, `truncate`, `time_ago`,
  `number_to_currency`, `join_path`,
  `urls.*`, `csrf_token`, `render` a partial with locals, `@items.each`, and
  the layout itself. The probe page returns 200 and its assertions check the
  rendered names, not just the status. The mailer page renders
  `views/mailer/order_confirmation.text.erb` and `.html.erb` with an assign.

## What the probe does not cover

- **The specs' snippets as written.** The probe uses the corrections above.
  `cargo check` was not run on the three spec files themselves (they are
  Markdown, not a crate); the line references above are the places to edit.
- **Postgres and MySQL adapter code.** The probe's direct `iron` dependency
  disables default features and enables `sqlite` only. Feature unification
  through the layer-5 crates still compiles the drivers, but no
  `PostgresAdapter`/`MysqlAdapter` call is exercised. The five-adapter claim is
  a compile-level claim, not a test.
- **The file database at runtime.** `Database::file` compiles; the runtime
  tests use memory and SQLite. Checkout's “no transaction on the file adapter”
  decision is not measured.
- **Server and request edges.** `Application::run`, real sockets, sessions and
  CSRF across a browser, multipart bodies, uploads through a route, cable
  WebSocket transport, SMTP network delivery, storage signed URLs, and
  `asset_path`/`t()` (the probe page does not call them; `asset_path` needs a
  compiled manifest and `t` needs translations).
- **Recursive comment rendering.** The probe renders a partial with a local,
  not Lobsters' self-including comment partial. The engine's one-level `each`
  and `render` are proven; the depth-8 tree builder is app code.
- **SQL semantics.** Uniqueness enforcement, join direction and `group_by`
  behavior are validated only against the in-memory adapter.

## Where the probe lives

| File | What it exercises |
|---|---|
| `api-probe/src/models.rs` | one model per spec table, including `NestedAttributes` |
| `api-probe/src/schema.rs` | one migration, every column type and schema op, indexes, the attachment migration |
| `api-probe/src/routes.rs` | every route DSL call, including the corrected POST/collection/session shapes |
| `api-probe/src/controllers.rs` | filters, rescue, seven actions, custom `action`, params, nested rows, multipart, flash/session |
| `api-probe/src/queries.rs` | the full query/association/dirty/transaction surface |
| `api-probe/src/services.rs` | jobs, mail, cable and storage |
| `api-probe/src/session_surface.rs` | the session/flash surface used by auth, cart and checkout |
| `api-probe/src/helpers_view.rs`, `views/probe/*` | the template-helper page |
| `api-probe/tests/probe.rs` | the 17 runtime checks |
