# gws Gmail Sub-Skill

Covers all Gmail operations via `gws gmail`. Always run `gws auth status` first — Gmail requires
at minimum the `https://www.googleapis.com/auth/gmail.modify` scope (or `gmail.readonly` for read-only).

---

## Helper Commands (Recommended for Common Tasks)

### `+triage` — Inbox Overview
```bash
# Default: up to 20 unread messages in table format
gws gmail +triage

# Show 5 most recent unread
gws gmail +triage --max 5

# Filter by custom query (Gmail search syntax)
gws gmail +triage --query 'from:boss@example.com'
gws gmail +triage --query 'subject:invoice is:unread'
gws gmail +triage --query 'has:attachment is:unread'

# Include label names
gws gmail +triage --labels

# Output as JSON for piping
gws gmail +triage --format json | jq '.[].subject'

# Get message IDs for further processing
gws gmail +triage --format json | jq -r '.[].id'
```

### `+read` — Read a Message
```bash
# Read message body (plain text, auto-decoded from HTML)
gws gmail +read --id MESSAGE_ID

# Include From/To/Subject/Date headers
gws gmail +read --id MESSAGE_ID --headers

# Get HTML body
gws gmail +read --id MESSAGE_ID --html

# Get as JSON (for programmatic access)
gws gmail +read --id MESSAGE_ID --format json
gws gmail +read --id MESSAGE_ID --format json | jq '.body'

# Combine: get message ID from triage, then read it
MSG_ID=$(gws gmail +triage --format json | jq -r '.[0].id')
gws gmail +read --id "$MSG_ID" --headers
```

### `+send` — Compose and Send Email
```bash
# Basic send
gws gmail +send --to alice@example.com --subject 'Hello' --body 'Hi Alice!'

# Multiple recipients (comma-separated)
gws gmail +send --to 'alice@example.com,bob@example.com' --subject 'Hello all' --body 'Hi!'

# With CC and BCC
gws gmail +send \
  --to alice@example.com \
  --cc bob@example.com \
  --bcc charlie@example.com \
  --subject 'Meeting notes' \
  --body 'Please find the notes below.'

# HTML email (fragment tags only — no <html>/<body> wrapper needed)
gws gmail +send \
  --to alice@example.com \
  --subject 'Report' \
  --body '<h1>Monthly Report</h1><p>Here is a <b>summary</b>.</p>' \
  --html

# With file attachment (can repeat -a multiple times; total limit: 25MB)
gws gmail +send \
  --to alice@example.com \
  --subject 'Report' \
  --body 'See attached' \
  -a report.pdf

# Multiple attachments
gws gmail +send --to alice@example.com --subject 'Files' --body 'Two files' \
  -a summary.pdf -a data.csv

# Send from alias
gws gmail +send \
  --to alice@example.com \
  --from alias@example.com \
  --subject 'Hello' \
  --body 'Hi!'

# Save as draft (don't send yet)
gws gmail +send \
  --to alice@example.com \
  --subject 'Draft' \
  --body 'Work in progress' \
  --draft

# Dry run (validate without sending)
gws gmail +send --to alice@example.com --subject 'Test' --body 'Hi' --dry-run
```

### `+reply` — Reply to a Message
```bash
# Simple reply (auto-sets In-Reply-To, References, threadId)
gws gmail +reply --message-id MESSAGE_ID --body 'Thanks, got it!'

# With CC
gws gmail +reply --message-id MESSAGE_ID --body 'Looping in Carol' --cc carol@example.com

# Add extra To recipient
gws gmail +reply --message-id MESSAGE_ID --body 'Adding Dave' --to dave@example.com

# HTML reply
gws gmail +reply --message-id MESSAGE_ID --body '<b>Bold reply</b>' --html

# With attachment
gws gmail +reply --message-id MESSAGE_ID --body 'Updated version' -a updated.docx

# Save as draft reply
gws gmail +reply --message-id MESSAGE_ID --body 'Draft reply' --draft
```

### `+reply-all` — Reply to All
```bash
gws gmail +reply-all --message-id MESSAGE_ID --body 'Thanks everyone!'
gws gmail +reply-all --message-id MESSAGE_ID --body 'Notes attached' -a notes.pdf
```

### `+forward` — Forward a Message
```bash
# Basic forward
gws gmail +forward --message-id MESSAGE_ID --to dave@example.com

# With a note above the forwarded content
gws gmail +forward --message-id MESSAGE_ID --to dave@example.com --body 'FYI see below'

# Without original attachments
gws gmail +forward --message-id MESSAGE_ID --to dave@example.com --no-original-attachments

# Add your own extra attachment
gws gmail +forward --message-id MESSAGE_ID --to dave@example.com -a notes.pdf

# HTML forward with note
gws gmail +forward --message-id MESSAGE_ID --to dave@example.com --body '<p>FYI</p>' --html

# Save as draft
gws gmail +forward --message-id MESSAGE_ID --to dave@example.com --draft
```

### `+watch` — Stream New Emails (Real-Time)
Requires a GCP project with Pub/Sub enabled.
```bash
# Start watching (creates Pub/Sub topic/subscription automatically)
gws gmail +watch --project my-gcp-project

# Filter to INBOX only
gws gmail +watch --project my-gcp-project --label-ids INBOX

# Pull once and exit
gws gmail +watch --project my-gcp-project --label-ids INBOX --once

# Use existing Pub/Sub subscription
gws gmail +watch --subscription projects/my-project/subscriptions/my-sub

# Write each email to a file
gws gmail +watch --project my-gcp-project --output-dir ./emails

# Auto-cleanup Pub/Sub resources on exit
gws gmail +watch --project my-gcp-project --cleanup

# Custom poll settings
gws gmail +watch --project my-gcp-project \
  --poll-interval 10 \
  --max-messages 5 \
  --msg-format metadata
```

---

## Raw API — `gws gmail users`

### Messages

```bash
# List messages (search with Gmail query syntax)
gws gmail users messages list --params '{"userId": "me", "q": "is:unread", "maxResults": 10}'
gws gmail users messages list --params '{"userId": "me", "q": "from:boss", "labelIds": ["INBOX"]}'

# Get full message (with all parts)
gws gmail users messages get --params '{"userId": "me", "id": "MESSAGE_ID", "format": "full"}'

# Get metadata only (faster)
gws gmail users messages get --params '{"userId": "me", "id": "MESSAGE_ID", "format": "metadata"}'

# Trash a message (safer than delete)
gws gmail users messages trash --params '{"userId": "me", "id": "MESSAGE_ID"}'

# Restore from trash
gws gmail users messages untrash --params '{"userId": "me", "id": "MESSAGE_ID"}'

# Permanently delete (irreversible!)
gws gmail users messages delete --params '{"userId": "me", "id": "MESSAGE_ID"}' --dry-run

# Batch delete
gws gmail users messages batchDelete \
  --params '{"userId": "me"}' \
  --json '{"ids": ["ID1", "ID2", "ID3"]}'

# Modify labels (mark as read)
gws gmail users messages modify \
  --params '{"userId": "me", "id": "MESSAGE_ID"}' \
  --json '{"removeLabelIds": ["UNREAD"]}'

# Mark as starred
gws gmail users messages modify \
  --params '{"userId": "me", "id": "MESSAGE_ID"}' \
  --json '{"addLabelIds": ["STARRED"]}'

# Move to label/folder
gws gmail users messages modify \
  --params '{"userId": "me", "id": "MESSAGE_ID"}' \
  --json '{"addLabelIds": ["LABEL_ID"], "removeLabelIds": ["INBOX"]}'

# Send raw message
gws gmail users messages send \
  --params '{"userId": "me"}' \
  --json '{"raw": "BASE64_ENCODED_RFC2822_MESSAGE"}'
```

### Threads

```bash
# List threads
gws gmail users threads list --params '{"userId": "me", "q": "subject:invoice"}'

# Get a thread
gws gmail users threads get --params '{"userId": "me", "id": "THREAD_ID"}'

# Trash a thread
gws gmail users threads trash --params '{"userId": "me", "id": "THREAD_ID"}'

# Delete a thread permanently
gws gmail users threads delete --params '{"userId": "me", "id": "THREAD_ID"}' --dry-run
```

### Labels

```bash
# List all labels
gws gmail users labels list --params '{"userId": "me"}'

# Get a specific label
gws gmail users labels get --params '{"userId": "me", "id": "LABEL_ID"}'

# Create a new label
gws gmail users labels create \
  --params '{"userId": "me"}' \
  --json '{"name": "MyLabel", "labelListVisibility": "labelShow", "messageListVisibility": "show"}'

# Update label color
gws gmail users labels update \
  --params '{"userId": "me", "id": "LABEL_ID"}' \
  --json '{"color": {"backgroundColor": "#16a766", "textColor": "#ffffff"}}'

# Delete a label
gws gmail users labels delete --params '{"userId": "me", "id": "LABEL_ID"}' --dry-run
```

### Drafts

```bash
# List drafts
gws gmail users drafts list --params '{"userId": "me"}'

# Get draft
gws gmail users drafts get --params '{"userId": "me", "id": "DRAFT_ID"}'

# Send a draft
gws gmail users drafts send --params '{"userId": "me"}' --json '{"id": "DRAFT_ID"}'

# Delete a draft
gws gmail users drafts delete --params '{"userId": "me", "id": "DRAFT_ID"}'
```

### Filters & Settings

```bash
# List filters
gws gmail users settings filters list --params '{"userId": "me"}'

# Create a filter (e.g., archive newsletters automatically)
gws gmail users settings filters create \
  --params '{"userId": "me"}' \
  --json '{
    "criteria": {"from": "newsletter@example.com"},
    "action": {"addLabelIds": ["LABEL_ID"], "removeLabelIds": ["INBOX"]}
  }'

# List send-as aliases
gws gmail users settings sendAs list --params '{"userId": "me"}'
```

### Attachments

```bash
# Get attachment data
gws gmail users messages attachments get \
  --params '{"userId": "me", "messageId": "MSG_ID", "id": "ATTACHMENT_ID"}' \
  --output ./attachment.pdf
```

---

## Gmail Search Query Syntax

Use with `--query` in `+triage` or `"q"` in raw `messages.list`:

| Query | Meaning |
|-------|---------|
| `is:unread` | Unread messages |
| `is:starred` | Starred messages |
| `from:alice@example.com` | From specific sender |
| `to:bob@example.com` | To specific recipient |
| `subject:invoice` | Subject contains word |
| `has:attachment` | Has file attachment |
| `filename:pdf` | Has PDF attachment |
| `label:INBOX` | In inbox |
| `after:2026/01/01` | After date |
| `before:2026/06/01` | Before date |
| `newer_than:7d` | Within last 7 days |
| `older_than:30d` | Older than 30 days |
| `in:trash` | In trash |
| `in:spam` | In spam |

Combine with spaces (AND) or `OR`:
```
from:alice@example.com has:attachment is:unread
subject:(meeting OR standup) newer_than:3d
```

---

## Common Recipes

### Process Unread Emails
```bash
# Get first 5 unread message IDs
IDS=$(gws gmail +triage --max 5 --format json | jq -r '.[].id')

# Read each one
for id in $IDS; do
  echo "=== $id ==="
  gws gmail +read --id "$id" --headers
done
```

### Mark All as Read (by label)
```bash
# Get IDs of unread messages
IDS=$(gws gmail users messages list \
  --params '{"userId":"me","q":"is:unread in:inbox","maxResults":100}' \
  | jq -r '[.messages[].id]')

# Batch modify
gws gmail users messages batchModify \
  --params '{"userId": "me"}' \
  --json "{\"ids\": $IDS, \"removeLabelIds\": [\"UNREAD\"]}"
```

### Export Inbox to JSON
```bash
gws gmail users messages list \
  --params '{"userId":"me","q":"in:inbox"}' \
  --page-all \
  | jq -s 'map(.messages[]) | unique_by(.id)' > inbox.json
```

---

## Gotchas

- `userId` is **always required** and should be `"me"` for the authenticated user
- `+read` automatically decodes base64 and converts HTML to plain text
- `+reply` sets `In-Reply-To` and `threadId` headers automatically (don't do this manually)
- Gmail `watch` expires after **7 days** — re-run to renew
- The `--draft` flag works on `+send`, `+reply`, `+reply-all`, and `+forward`
- `messages.delete` is **permanent** — prefer `messages.trash`
- Rate limits: 250 quota units/user/second; use `--page-delay` for batch operations
