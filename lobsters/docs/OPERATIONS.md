# Operations

This guide covers install, configuration, daily use, backup, reset and
troubleshooting for Lobsters on iron.

## Prerequisites

- Rust and Cargo, edition 2021.
- The iron submodule at `vendor/iron`, pinned to commit
  `f2644243e414bc86c9c1cccc822fa980d4de581d`. After a fresh clone run:
  ```sh
  git submodule update --init --recursive
  ```
- No network service is needed at run time. The app makes no outbound
  requests. Cargo needs network access once to fetch crates.

## Build and run

From the workspace root:

```sh
cargo run --manifest-path lobsters/Cargo.toml
```

Open <http://127.0.0.1:3000>.

For a release binary:

```sh
cargo build --release --manifest-path lobsters/Cargo.toml
./lobsters/target/release/lobsters
```

On Windows the binary is `lobsters\target\debug\lobsters.exe` or under your
`CARGO_TARGET_DIR`.

### Low disk space

```sh
export CARGO_TARGET_DIR=D:/huginn-target
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
```

The binary is then at `D:/huginn-target/debug/lobsters.exe` on Windows.

### Stop and start on Windows

The running executable is locked. Stop it before a build, test or replace:

```sh
netstat -ano | grep 3000
taskkill //PID <pid> //F
```

Run from the workspace root or give absolute paths. Relative `IRON_DATABASE`
paths depend on the working directory.

## First run

`lobsters::prepare` runs:

1. All migrations. Nine tables and their indexes are created if missing.
2. Starter tag seed when `tags` is empty: `rust`, `programming`, `web`,
   `news`, `ask`.

There is no seeded user. Open `/signup` and create the first account. That
account becomes admin and moderator. Later sign-ups are normal users. If you
expose the app to a network, create the first account yourself before anyone
else reaches it, because the first account gets moderation rights.

The `migrate` argument applies migrations and exits without serving:

```sh
cargo run --manifest-path lobsters/Cargo.toml -- migrate
```

It prints the applied migration count. `prepare` runs migrations on every
start, so a separate migrate step is optional.

Default files:

| Path | Contents |
|---|---|
| `lobsters/db/development.json` | Database when no database variable is set |
| `lobsters/db/development.sqlite3` | Database if you choose the SQLite URL |
| `lobsters/storage/` | Configured storage root; unused by current features |
| `lobsters/target/` | Cargo output with the default target folder |

Runtime data is not committed. The root `.gitignore` excludes every `target/`
folder, `.freebuff/` and generated data folders.

## Configuration

| Variable | Default | Notes |
|---|---|---|
| `PORT` | `3000` | HTTP port |
| `HOST` | framework default | Listen address |
| `IRON_DATABASE` | `lobsters/db/development.json` | JSON path or `sqlite:<path>` |
| `IRON_ENV` | development | Framework environment |
| `CARGO_TARGET_DIR` | Cargo default | Build output |
| `RUST_LOG` | framework default | Framework logging, if used |

The SQLite adapter is compiled into the workspace iron dependency. Pick JSON
or SQLite before you create data. There is no automatic migration between
them.

### SQLite

```sh
IRON_DATABASE=sqlite:lobsters/db/development.sqlite3 \
  cargo run --manifest-path lobsters/Cargo.toml
```

Use SQLite when you want a single file that many external tools can inspect,
or as the step toward a multi-process deployment. Multi-process writes to
counters are not tested or locked for this app yet; run one app process.

### Port in use

```sh
PORT=3005 cargo run --manifest-path lobsters/Cargo.toml
```

Check the startup output for the actual listen address.

## Daily use

### Create the first account

1. Open `/signup`.
2. Enter a username, email and a password of at least 8 characters twice.
3. Leave the invitation code blank on a fresh install.
4. Submit. You are signed in and redirected to `/`.

The header shows your username and, for the first account, **Moderator**.

### Submit a story

1. Choose **Submit a story** on the home or story list page.
2. Enter a title.
3. Enter a link URL, or some text, or both. At least one is required.
4. Enter up to five tags separated by spaces or commas.
5. Submit. The story opens at `/s/<short_id>`.

Editing keeps votes and comments. Saving new tags replaces the story's tag
list; a new valid tag name is created automatically.

### Browse and filter

- `/` and `/stories` show hottest first.
- `/stories/newest` shows newest first; `/stories/recent` limits to 24 hours.
- `?tag=rust` on `/stories` filters by tag. Tag cards link there and to
  `/tags/:id`.
- `/tags` lists tags with visible story counts.
- `/search?q=word` matches story titles case-insensitively.

Each list shows 25 stories per page. Use **← Previous** and **Next →**.

### Comment and vote

Open a story to comment. Use **Reply** under a comment for a threaded reply.
**Upvote** and **Unvote** appear for signed-in users on stories and comments.
**Save story** / **Unsave** toggles the saved row. Story authors can **Edit**
or **Delete** their story. Comment authors can delete their own comment; the
placeholder stays with children below it. There is no comment edit link in
the UI yet; the edit form is mounted at
`/stories/:story_id/comments/:id/edit` for a signed-in author.

### Invite someone

Choose **Invite** in the header to open `/invitations`. Optionally enter an email
address, create the code, and send the `/signup?invite=CODE` path. The code
works once. A signed-in user without admin sees their own invitations; an
admin sees all invitations.

### Moderate

1. Sign in as a moderator or admin.
2. Open **Moderator** in the header.
3. Review each flagged story or comment with its reason and flagger.
4. **Approve** clears the flag and keeps the content.
5. **Remove** hides a story or comment and clears related flags.

Removed stories return 404 to the public and disappear from lists, search and
tag counts. Staff can still open the story URL and see the removal banner.
Removed comments show `[removed by a moderator]`.

### Profile and settings

Open your username in the header to see karma, about text, recent stories and
the **Comments** tab. **Edit settings** changes email, about, email
notification preference and password. Leave both password fields blank to
keep the current password. Notification preference is stored but no e-mail is
sent.

## Database operations

### Backup

Stop the app first. Copy the database file:

```sh
cp lobsters/db/development.json backup/lobsters.json
```

For SQLite, stop the app and copy the `.sqlite3` file. A live copy can be
inconsistent.

### Restore

1. Stop the app.
2. Replace the database file with the backup.
3. Start the app and check the front page and a story.

### Reset

This deletes all accounts, stories, comments, votes and invitations:

```sh
rm lobsters/db/development.json
cargo run --manifest-path lobsters/Cargo.toml
```

For SQLite remove the `.sqlite3` file (and any `-wal`/`-shm` files) instead.
On the next start migrations run and the five starter tags are seeded. There
is no seeded user: the next sign-up becomes admin and moderator.

## Deployment notes

This app suits a trusted local network or a small single-process server. For
a public deployment:

- Put it behind a TLS reverse proxy.
- Create the first account before opening access so a stranger does not become
  admin.
- Restrict or review sign-up if you want invitation-only growth. The app
  accepts a blank invitation code; it does not force one.
- Back up the database on a schedule.
- Run one app process. Multi-process support is not tested for this port.
- Monitor disk space and process health.

There is no health endpoint. `GET /sessions/new` is a simple liveness check
because it does not need a session or database write.

## Troubleshooting

| Symptom | Likely cause | Fix |
|---|---|---|
| `Address already in use` | Another process owns the port | Stop it or set `PORT` |
| Sign-up says username/email taken | The row already exists | Sign in or pick another value |
| Sign-in fails with a generic message | Wrong email or password | Check the account; there is no reset flow, use another admin or reset the DB |
| First account has no Moderator link | Another account was created first | The first row in `users` owns the flags; use it or reset the DB |
| No stories appear after moderation | Story is moderated | Staff can open `/s/<short_id>`; approve cannot undo removal, edit the row or reset |
| Tag counts look low | Moderated stories are excluded | Expected |
| Invitation rejected | Code was used or mistyped | Check `/invitations`; codes are upper-case and single-use |
| Build fails because `lobsters.exe` is locked | Server is running | Stop the server, then build |
| `clippy` fails in `vendor/iron` | Submodule wrong or edited | `git submodule update --init --recursive`; restore pin `f264424` |

## Logs

The app prints its route listing at startup, then HTTP and framework log
lines to standard output. Run it in a terminal or capture output with your
process manager. Fatal startup errors (config, migration) stop the process
with an error message. Request-level 404/403 pages are responses, not server
errors.

## Manual smoke check

After a build, with the server running on port 3005:

```sh
PORT=3005 D:/huginn-target/debug/lobsters.exe
```

1. Open <http://127.0.0.1:3005/>.
2. Sign up the first account.
3. Submit a link story and a text story.
4. Open the story, post a comment and a reply, and upvote.
5. Check `/tags`, `/search?q=...`, `/stories/recent` and your profile.
6. Flag a story, open **Moderator**, and approve or remove it.
7. Restart the app and confirm the data is still present.

Automated checks are in [Testing](TESTING.md). A browser look is still useful
for layout and spacing; the automated suite checks HTML, statuses and rows,
not pixels.
