# Agent options reference

Agent options are stored in the `agents.options` JSON column. The form shows a
textarea. On save the app parses the JSON into a typed `AgentOptions` enum and
validates it. An unknown `kind` or a bad field returns HTTP 422 with a message.
The same validation runs again before a job starts.

## Common form fields

| Field | Required | Meaning |
|---|---|---|
| `name` | Yes | Display name |
| `schedule` | Yes | `never`, `every_5m`, `hourly` or `daily` |
| `keep_events` | Yes | Newest event rows to keep; `0` none, negative all |
| `options` | Yes | JSON object with a `kind` |
| disabled toggle | No | Stops scheduling; manual run can still be used |

`kind` must match one of:

- `website`
- `rss`
- `post`
- `digest`
- `trigger`

A different kind, including Huginn's `javascript`, is rejected with the list of
supported kinds.

## Website

Fetch a page and extract one event per matching item.

```json
{
  "kind": "website",
  "url": "https://example.com/news",
  "selectors": {
    "item": "article",
    "title": "h2",
    "link": "a",
    "byline": ".byline"
  }
}
```

| Field | Type | Rule |
|---|---|---|
| `url` | string | Valid `http` or `https` URL |
| `selectors` | object | At least one field; keys and values not blank |
| `selectors.item` | CSS selector | Optional repeating element |
| other selectors | CSS selector | Read inside each item or the whole document |

Behaviour:

- `item` is reserved. It selects the repeating elements and is not emitted as
  a field.
- If `item` is present, each field reads the first match inside that item.
- If `item` is absent, the fields read the whole document and produce one event.
- Missing elements produce `""`.
- A page with no item match produces no events.
- Every CSS selector must parse when the agent is saved.

Example output for two articles:

```json
{"title":"First","link":"/one","byline":"Ada"}
{"title":"Second","link":"/two","byline":"Ben"}
```

## RSS

Poll an RSS or Atom feed and emit each new entry.

```json
{
  "kind": "rss",
  "url": "https://example.com/feed.xml",
  "dedupe_on": "guid"
}
```

| Field | Type | Rule |
|---|---|---|
| `url` | string | Valid `http` or `https` URL |
| `dedupe_on` | string | `guid` or `link` |

Each entry becomes:

```json
{
  "guid": "tag:example.com,2026:1",
  "link": "https://example.com/one",
  "title": "First post",
  "summary": "A short summary",
  "published": "2026-12-08T10:00:00+00:00"
}
```

Dedupe rules:

- Entries with an empty selected key are skipped.
- Duplicate keys in one feed are emitted once.
- Keys are stored in `agent_memories` under `rss_dedupe:<field>`.
- The memory survives event retention, event deletion and restarts.
- A first run on an older install falls back to keys in existing events.

Do not change `dedupe_on` unless you want the new field to start with no
history. The old memory remains under its old key.

## Post

Forward an inbound event to an HTTP endpoint. Post needs a link from another
agent. It stores no output event.

```json
{
  "kind": "post",
  "url": "https://example.com/hook",
  "method": "post",
  "format": "json",
  "payload": {
    "title": "{{title}}",
    "score": "{{score}}",
    "text": "New item: {{title}}",
    "user": "{{user}}"
  }
}
```

| Field | Type | Rule |
|---|---|---|
| `url` | string | Valid `http` or `https` URL |
| `method` | string | `post`, `put` or `patch` (case-insensitive) |
| `format` | string | `form` or `json`; **default `form`** |
| `payload` | object | Key to template string map |

### Placeholders

- `{{title}}` uses a dot path.
- `{{user.name}}` uses a nested dot path.
- `{{/user/name}}` uses a JSON pointer.
- A whole-field placeholder keeps the JSON type. `{{score}}` can yield the
  number `7`, and `{{user}}` can yield an object.
- A mixed string is always text: `"score={{score}}"` yields `"score=7"`.
- An unknown path leaves `{{path}}` in place. Add a link and an inbound event
  if all values are unresolved.

### Body formats

`format: "json"` sends the object as JSON with the source types.

`format: "form"` sends form fields. Non-string values are converted to JSON
text: a number `7` becomes `"7"`, an object becomes its JSON string.

A non-2xx response fails the run and writes an error log. There is no retry
inside the Post handler; a failed run can be retried by the job.

## Digest

Collect inbound events and emit one event when the buffer is ready.

```json
{
  "kind": "digest",
  "count": 5,
  "max_age_hours": 24
}
```

| Field | Type | Rule |
|---|---|---|
| `count` | positive integer | Minimum number of buffered events |
| `max_age_hours` | positive integer | Maximum age of the oldest buffered event |

Behaviour:

- Each inbound event is appended to `agent_memories["digest_buffer"]`.
- The buffer is durable across retention and restarts.
- A digest fires when the buffer count reaches `count`, or when the oldest
  entry is at least `max_age_hours` old.
- A scheduled run with no inbound event can flush an old buffer.
- The output is one event:
  ```json
  {"kind":"digest","events":[...],"count":3}
  ```
- A buffered event does not propagate.
- After the digest event is stored, the buffer is cleared.
- If the digest event cannot be stored, the buffer is not cleared.

Give the digest a schedule if it must flush by age without new inbound events.
Give it a link if it must receive events.

## Trigger

Pass an inbound event only when a JSON path matches a comparison.

```json
{
  "kind": "trigger",
  "path": "score",
  "op": "gt",
  "value": "10"
}
```

| Field | Type | Rule |
|---|---|---|
| `path` | string | Dot path or JSON pointer; not blank |
| `op` | string | `eq`, `neq`, `gt`, `lt` or `contains` |
| `value` | string | Comparison value; required for `contains` |

Path examples:

- `title` — top-level field.
- `user.name` — nested field.
- `/user/name` — JSON pointer.

Comparison rules:

| Op | Behaviour |
|---|---|
| `eq` | String, number, boolean or null equality |
| `neq` | Negation of `eq` |
| `gt` | Actual and expected must parse as numbers |
| `lt` | Actual and expected must parse as numbers |
| `contains` | Substring for a string; member match for an array |

A missing path returns no match. A passing trigger emits the whole inbound
payload. A failing trigger emits no event and does not propagate.

## Full examples by use case

### Watch a news page and post new titles

Website selectors:

```json
{
  "kind": "website",
  "url": "https://example.com/news",
  "selectors": {"item": "article", "title": "h2", "link": "a"}
}
```

Post payload:

```json
{
  "kind": "post",
  "url": "https://example.com/hook",
  "method": "post",
  "format": "json",
  "payload": {"title": "{{title}}", "url": "{{link}}"}
}
```

Create a link from the Website agent to the Post agent.

### Send only high scores

Trigger:

```json
{
  "kind": "trigger",
  "path": "score",
  "op": "gt",
  "value": "10"
}
```

Link a source agent to the Trigger. Link the Trigger to a Post or another
receiver to act on matches.

### Daily digest

```json
{
  "kind": "digest",
  "count": 20,
  "max_age_hours": 24
}
```

Set the schedule to `daily` and link several agents into the Digest. It emits
at 20 events or after 24 hours, whichever comes first.

## Validation messages

The app returns 422 and names the problem. Common messages:

- `unknown agent kind ...; supported: website, rss, post, digest, trigger`
- `options: url must be a valid http(s) URL`
- `options: website selectors cannot be empty`
- `options: <field> has an invalid CSS selector`
- `options: rss dedupe_on must be guid or link`
- `options: post method must be post, put or patch`
- `options: post format must be form or json`
- `options: digest count must be positive`
- `options: digest max_age_hours must be positive`
- `options: trigger op must be eq, neq, gt, lt or contains`
- `options: contains needs a value`

A run with missing inbound data reports: `a post agent needs an inbound event;
link another agent to it`. The same message applies to Trigger.

## Notes and limits

- There is no per-kind form. The JSON textarea is a deliberate UI divergence.
- There is no Liquid. Only `{{path}}` interpolation is supported.
- There is no agent dry run. Use **Run now** and read the run, log and events.
- Option secrets are not stored. Do not put API tokens in options; they are
  plain text in the database.
- A Website selector reads text, not attributes. Use a selector that contains
  the text you need. An `href` attribute is not extracted.
