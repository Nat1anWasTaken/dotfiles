---
name: gws
description: >
  Comprehensive skill for the `gws` (Google Workspace CLI) tool. Use this skill whenever the user
  wants to interact with Google Workspace services from the command line, including Gmail, Drive,
  Sheets, Calendar, Docs, Chat, Tasks, People, Slides, Forms, Keep, Meet, Classroom, Apps Script,
  Workspace Events, Admin Reports, and Model Armor. Trigger on any mention of reading email,
  managing files in Drive, writing to Sheets, creating calendar events, sending Chat messages,
  managing contacts, or any cross-service Workspace automation workflow.
---

# gws — Google Workspace CLI

## How to Use This Skill

Follow this order — do **not** check auth status upfront:

1. **Read the sub-skill** for the relevant service (see [Sub-Skills](#sub-skills) below).
2. **Run the task** using the commands and patterns from the sub-skill.
3. **If the command fails with exit code `2` (Auth Error)**: stop immediately and tell the user:
   > "Authentication failed. Please run `gws auth login --services <service>` (or `gws auth login --full` for all services) in your terminal, then try again."
   Do **not** attempt to debug or inspect the auth state — auth setup is complex and requires user action.

---

## Sub-Skills

Read the relevant sub-skill file **before** constructing any commands:

| Service(s) | Sub-Skill |
|---|---|
| Gmail | [sub-skills/gmail.md](sub-skills/gmail.md) |
| Drive | [sub-skills/drive.md](sub-skills/drive.md) |
| Sheets | [sub-skills/sheets.md](sub-skills/sheets.md) |
| Calendar | [sub-skills/calendar.md](sub-skills/calendar.md) |
| Docs | [sub-skills/docs.md](sub-skills/docs.md) |
| Chat | [sub-skills/chat.md](sub-skills/chat.md) |
| Tasks | [sub-skills/tasks.md](sub-skills/tasks.md) |
| People / Contacts | [sub-skills/people.md](sub-skills/people.md) |
| Cross-service workflows | [sub-skills/workflow.md](sub-skills/workflow.md) |
| Admin Reports, Slides, Forms, Keep, Meet, Classroom, Apps Script, Events, Model Armor | [sub-skills/admin-and-misc.md](sub-skills/admin-and-misc.md) |

---

## Overview

`gws` is a CLI tool that provides structured access to Google Workspace APIs. It is installed at `/opt/homebrew/bin/gws` (version 0.22.5).

**General Syntax:**
```
gws <service> <resource> [sub-resource] <method> [flags]
gws schema <service.resource.method> [--resolve-refs]
```

**Output Formats** (all commands support `--format`):
- `json` (default) — machine-readable, pipe to `jq`
- `table` — human-readable columns
- `yaml` — YAML output
- `csv` — spreadsheet-friendly

**Pagination** (for list operations):
- `--page-all` — auto-paginate, outputs NDJSON (one JSON object per page)
- `--page-limit <N>` — cap pages (default: 10)
- `--page-delay <MS>` — delay between pages (default: 100ms)

**Dry Run & Validation:**
- `--dry-run` — validate request locally without calling the API; always use before destructive operations

**Schema Inspection:**
```bash
gws schema <service>.<resource>.<method>           # Inspect parameters/body schema
gws schema <service>.<resource>.<method> --resolve-refs  # Inline all $ref definitions
```

---

## Error Codes

| Code | Meaning | What to Do |
|------|---------|-----------|
| `0` | Success | — |
| `1` | API Error (Google returned error) | Check params, permissions |
| `2` | **Auth Error** (missing/invalid creds) | **Stop. Tell the user to run `gws auth login --services <service>`** |
| `3` | Validation Error (bad args/input) | Check required flags |
| `4` | Discovery Error (can't fetch schema) | Check network; retry |
| `5` | Internal Error | Report bug |

---

## Services Summary

| Service | Alias | Description |
|---------|-------|-------------|
| `drive` | — | Files, folders, shared drives |
| `sheets` | — | Read/write spreadsheets |
| `gmail` | — | Send, read, manage email |
| `calendar` | — | Calendars and events |
| `docs` | — | Google Docs |
| `slides` | — | Google Slides presentations |
| `tasks` | — | Task lists and tasks |
| `people` | — | Contacts and profiles |
| `chat` | — | Chat spaces and messages |
| `classroom` | — | Classes, rosters, coursework |
| `forms` | — | Google Forms |
| `keep` | — | Google Keep notes |
| `meet` | — | Google Meet conferences |
| `events` | — | Workspace Events subscriptions |
| `admin-reports` | `reports` | Audit logs, usage reports |
| `script` | — | Google Apps Script |
| `workflow` | `wf` | Cross-service automation helpers |
| `modelarmor` | — | AI content safety filtering |

---

## Universal Patterns

### Discover Parameters for Any Command
Always use `gws schema` to inspect the full API schema before using complex `--params` or `--json`:
```bash
gws schema drive.files.list
gws schema gmail.users.messages.list --resolve-refs
gws schema calendar.events.insert --resolve-refs
```

### Pass Query Parameters (`--params`)
```bash
# Single param
gws drive files list --params '{"pageSize": 20}'

# Multiple params
gws gmail users messages list --params '{"userId": "me", "q": "is:unread", "maxResults": 10}'

# Complex query
gws drive files list --params '{"q": "mimeType=\"application/vnd.google-apps.folder\" and trashed=false", "fields": "files(id,name)"}'
```

### Pass Request Bodies (`--json`)
```bash
gws calendar events insert --json '{
  "summary": "Team Sync",
  "start": {"dateTime": "2026-06-01T10:00:00-07:00"},
  "end": {"dateTime": "2026-06-01T10:30:00-07:00"}
}' --params '{"calendarId": "primary"}'
```

### Filter Output with `jq`
```bash
# Extract specific fields
gws drive files list --params '{"pageSize": 5}' | jq '.files[] | {id, name, mimeType}'

# Get just IDs
gws drive files list | jq -r '.files[].id'

# Filter by condition
gws calendar events list --params '{"calendarId": "primary"}' | jq '.items[] | select(.status == "confirmed")'
```

### Auto-Paginate Large Lists
```bash
# Get all files (up to 10 pages by default)
gws drive files list --page-all | jq -s 'map(.files[]) | length'

# Custom page limit
gws drive files list --page-all --page-limit 50 --page-delay 200
```

### Output to File
```bash
# Export as CSV
gws drive files list --format csv > files.csv

# Binary download
gws drive files get --params '{"fileId": "ID", "alt": "media"}' --output ./myfile.pdf
```

### Safe Testing with `--dry-run`
```bash
# Always test destructive operations first
gws drive files delete --params '{"fileId": "ID"}' --dry-run
gws gmail users messages trash --params '{"userId": "me", "id": "MSG_ID"}' --dry-run
```

---

## Common Cross-Service Recipes

### Daily Briefing
```bash
# Today's calendar + unread emails
gws calendar +agenda --today --format table
gws gmail +triage --max 10 --format table
```

### Email → Task → Calendar
```bash
# 1. Find email
MSG_ID=$(gws gmail +triage --format json | jq -r '.[0].id')
# 2. Read it
gws gmail +read --id "$MSG_ID" --headers
# 3. Convert to task
gws workflow +email-to-task --message-id "$MSG_ID"
# 4. Check your agenda
gws calendar +agenda --week
```

### Upload File and Announce in Chat
```bash
# 1. Upload to Drive
FILE_ID=$(gws drive +upload ./report.pdf | jq -r '.id')
# 2. Announce in Chat space
gws workflow +file-announce --file-id "$FILE_ID" --space spaces/XXXXXXX
```

### Standup Summary
```bash
gws workflow +standup-report --format table
```

---

## Tips & Gotchas

- **`userId`**: Gmail API always requires `"userId": "me"` for the authenticated user
- **`calendarId`**: Use `"primary"` for the user's primary calendar
- **ISO 8601 datetimes**: Always include timezone offset (e.g., `2026-06-01T10:00:00-07:00`)
- **Drive MIME types**: Use `application/vnd.google-apps.*` for Google Docs/Sheets/Slides
- **Pagination**: List operations return a `nextPageToken`; use `--page-all` to auto-paginate
- **Fields mask**: Use `"fields"` param to reduce response size (e.g., `"fields": "files(id,name)"`)
- **Shared drives**: Add `"includeItemsFromAllDrives": true` and `"supportsAllDrives": true` params
- **`--dry-run`**: Never omit this on first use of write/delete commands
- **Rate limits**: Use `--page-delay` to slow down pagination and avoid 429 errors

---

## Auth Reference (for user guidance only — do not run these proactively)

If the user asks how to set up or fix auth, share these commands:

```bash
gws auth login                   # Login with default scopes
gws auth login --readonly        # Read-only scopes only
gws auth login --full            # All scopes including pubsub + cloud-platform
gws auth login --services drive,gmail,sheets   # Limit to specific services
gws auth status                  # Show current auth state (token expiry, scopes, etc.)
gws auth setup --project MY_PROJECT --login    # First-time setup with GCP project
gws auth logout                  # Clear saved credentials and token cache
```

**First-time setup:**
```bash
# Option 1: Use gws auth setup (requires gcloud)
gws auth setup --project my-gcp-project --login

# Option 2: Manual — set credentials file, then login
export GOOGLE_WORKSPACE_CLI_CREDENTIALS_FILE=/path/to/credentials.json
gws auth login --services drive,gmail,sheets,calendar
```
