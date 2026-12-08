# Build log

A static, no-build blog for the apps in this workspace. Each post has a
rendered HTML page and a Markdown source.

## View

Open [`index.html`](index.html) directly in a browser. For working navigation
to the Markdown documents, serve the **workspace root**, not the `blog/`
folder:

```sh
bun blog/serve.js
```

Then open <http://127.0.0.1:3010/blog/index.html>. The script uses `BLOG_PORT`
if set. Serving `blog/` as the root makes `../APPS.md` and `../huginn/README.md`
unavailable; that is a serving choice, not a blog defect.

## 2026

- [2026-12-08 — Huginn on iron](huginn-on-iron.html) ·
  [Markdown source](2026-12-08-huginn-on-iron.md)

## Add a post

1. Copy a Markdown post and update the date, title, evidence and limits.
2. Copy an HTML post, or render the Markdown, and keep the site header,
   navigation and footer. The Markdown is the source; update both when the
   evidence changes.
3. Add the post to [`index.html`](index.html) and this list.
4. Add the app or contribution to [`APPS.md`](../APPS.md).
5. Add both links to the app's registry row.

A post should answer:

1. What was built?
2. Why does it matter?
3. What works now?
4. How was it checked?
5. What is still out of scope or unproven?
6. Where are the code, README and deeper documents?

The HTML is the published page. The Markdown is the source for easy editing and
text search. Keep both accurate.
