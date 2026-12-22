# gws Chat Sub-Skill

Covers Google Chat operations via `gws chat`. Requires at minimum the
`https://www.googleapis.com/auth/chat.messages` scope for sending messages.

---

## Helper Commands

### `+send` — Send a Message to a Space
```bash
# Send a plain text message
gws chat +send --space spaces/AAAAAAAAAAA --text 'Hello team!'

# Send a message with line breaks
gws chat +send --space spaces/AAAAAAAAAAA --text $'Line 1\nLine 2'

# Find space names first
gws chat spaces list | jq '.spaces[] | {name, displayName}'
SPACE=$(gws chat spaces list | jq -r '.spaces[0].name')
gws chat +send --space "$SPACE" --text 'Automated message'
```

---

## Spaces (`gws chat spaces`)

### List Spaces
```bash
# List all spaces
gws chat spaces list

# Get space names and display names
gws chat spaces list | jq -r '.spaces[] | "\(.name)\t\(.displayName)"'

# Filter to group spaces
gws chat spaces list | jq '.spaces[] | select(.spaceType == "SPACE")'

# Get DM spaces
gws chat spaces list | jq '.spaces[] | select(.spaceType == "DIRECT_MESSAGE")'
```

### Get Space Details
```bash
gws chat spaces get --params '{"name": "spaces/SPACE_ID"}'
```

### Create a Space
```bash
# Create a named space
gws chat spaces create \
  --json '{
    "spaceType": "SPACE",
    "displayName": "My Project Space"
  }'

# Create a space and add members (setup)
gws chat spaces setup \
  --json '{
    "space": {"spaceType": "SPACE", "displayName": "Project Alpha"},
    "memberships": [
      {"member": {"name": "users/USER_ID", "type": "HUMAN"}},
      {"member": {"name": "users/USER_ID_2", "type": "HUMAN"}}
    ]
  }'
```

### Find Direct Message Space
```bash
# Find existing DM with a user
gws chat spaces findDirectMessage --params '{"name": "users/USER_ID"}'
```

### Update / Delete Space
```bash
# Rename a space
gws chat spaces patch \
  --params '{"name": "spaces/SPACE_ID", "updateMask": "displayName"}' \
  --json '{"displayName": "New Space Name"}'

# Delete a space (permanent!)
gws chat spaces delete --params '{"name": "spaces/SPACE_ID"}' --dry-run
gws chat spaces delete --params '{"name": "spaces/SPACE_ID"}'
```

---

## Messages (`gws chat spaces messages`)

### List Messages
```bash
# List messages in a space
gws chat spaces messages list --params '{"parent": "spaces/SPACE_ID"}'

# With filter (e.g., by sender)
gws chat spaces messages list \
  --params '{"parent": "spaces/SPACE_ID", "filter": "sender.type = HUMAN"}'

# With page size
gws chat spaces messages list \
  --params '{"parent": "spaces/SPACE_ID", "pageSize": 25}'

# Get latest messages
gws chat spaces messages list \
  --params '{"parent": "spaces/SPACE_ID", "orderBy": "createTime desc", "pageSize": 10}'
```

### Get a Message
```bash
gws chat spaces messages get \
  --params '{"name": "spaces/SPACE_ID/messages/MESSAGE_ID"}'
```

### Create a Message
```bash
# Send a plain text message
gws chat spaces messages create \
  --params '{"parent": "spaces/SPACE_ID"}' \
  --json '{"text": "Hello from the API!"}'

# Send a message in a thread
gws chat spaces messages create \
  --params '{"parent": "spaces/SPACE_ID"}' \
  --json '{
    "text": "Threaded reply",
    "thread": {"name": "spaces/SPACE_ID/threads/THREAD_ID"}
  }'

# Send a card message (rich formatting)
gws chat spaces messages create \
  --params '{"parent": "spaces/SPACE_ID"}' \
  --json '{
    "cardsV2": [{
      "cardId": "card1",
      "card": {
        "header": {
          "title": "Deployment Alert",
          "subtitle": "Production environment"
        },
        "sections": [{
          "widgets": [
            {"textParagraph": {"text": "✅ Deployment completed successfully"}},
            {"textParagraph": {"text": "Version: v2.3.1 | Time: 14:30 UTC"}}
          ]
        }]
      }
    }]
  }'

# Send with both text and card
gws chat spaces messages create \
  --params '{"parent": "spaces/SPACE_ID"}' \
  --json '{
    "text": "New deployment:",
    "cardsV2": [{
      "cardId": "deploy",
      "card": {
        "sections": [{"widgets": [{"textParagraph": {"text": "v2.3.1 deployed to prod"}}]}]
      }
    }]
  }'
```

### Update a Message
```bash
# Update message text
gws chat spaces messages patch \
  --params '{"name": "spaces/SPACE_ID/messages/MESSAGE_ID", "updateMask": "text"}' \
  --json '{"text": "Updated message text"}'
```

### Delete a Message
```bash
gws chat spaces messages delete \
  --params '{"name": "spaces/SPACE_ID/messages/MESSAGE_ID"}' \
  --dry-run

gws chat spaces messages delete \
  --params '{"name": "spaces/SPACE_ID/messages/MESSAGE_ID"}'
```

---

## Members (`gws chat spaces members`)

### List Members
```bash
# List all members of a space
gws chat spaces members list --params '{"parent": "spaces/SPACE_ID"}'

# Get member emails
gws chat spaces members list \
  --params '{"parent": "spaces/SPACE_ID"}' \
  | jq '.memberships[] | {member: .member.name, state: .state}'
```

### Add a Member
```bash
# Add a user to a space
gws chat spaces members create \
  --params '{"parent": "spaces/SPACE_ID"}' \
  --json '{"member": {"name": "users/USER_ID", "type": "HUMAN"}}'
```

### Remove a Member
```bash
gws chat spaces members delete \
  --params '{"name": "spaces/SPACE_ID/members/MEMBERSHIP_ID"}'
```

---

## Space Events (`gws chat spaces spaceEvents`)

```bash
# List recent events in a space
gws chat spaces spaceEvents list \
  --params '{"parent": "spaces/SPACE_ID", "filter": "eventTypes:\"google.workspace.chat.message.v1.created\""}'
```

---

## Common Recipes

### Send CI/CD Notification
```bash
#!/bin/bash
SPACE="spaces/AAAAAAAAAAA"
STATUS="✅ Success"
BRANCH=$(git rev-parse --abbrev-ref HEAD)
COMMIT=$(git rev-parse --short HEAD)

gws chat +send \
  --space "$SPACE" \
  --text "$STATUS: Build for $BRANCH ($COMMIT) completed!"
```

### Alert on Script Failure
```bash
#!/bin/bash
run_job() {
  # ... job logic ...
  return 1  # simulate failure
}

if ! run_job; then
  gws chat +send \
    --space "spaces/AAAAAAAAAAA" \
    --text "⚠️ ALERT: Job failed at $(date). Check logs."
fi
```

### Daily Digest to Chat
```bash
# Combine calendar and gmail into a chat message
DIGEST=$(gws workflow +weekly-digest --format json | jq -r '
  "📅 This week: \(.meetingCount) meetings\n" +
  "📧 Unread: \(.unreadCount) emails"
')

gws chat +send --space "spaces/AAAAAAAAAAA" --text "$DIGEST"
```

### Find Space by Display Name
```bash
SPACE_NAME=$(gws chat spaces list \
  | jq -r '.spaces[] | select(.displayName == "My Project Space") | .name')
echo "Space: $SPACE_NAME"
```

### List All Messages in a Space (paginated)
```bash
gws chat spaces messages list \
  --params '{"parent": "spaces/SPACE_ID", "pageSize": 100}' \
  --page-all \
  | jq -s 'map(.memberships[]) | length'
```

---

## Chat Space Name Format

```
spaces/AAAAAAAAAAA              # Space resource name
spaces/AAAAAAAAAAA/messages/ID  # Message resource name
spaces/AAAAAAAAAAA/threads/ID   # Thread resource name
```

Get space IDs from the Chat UI URL: `https://mail.google.com/chat/u/0/#chat/space/SPACE_ID`

---

## Gotchas

- **Space names**: Always use the full resource name like `spaces/AAAAAAAAAAA`
- **`+send` space flag**: Accepts either `spaces/ID` or just the space resource name
- **Cards vs text**: Cards require `cardsV2` (not `cards`); always use `cardsV2` for current API
- **Thread replies**: Include `"thread": {"name": "..."}` to reply in a thread
- **User IDs**: Use Google Workspace user IDs (numeric) or email addresses in some contexts
- **Rate limits**: Be careful with notification spamming — Chat has per-space rate limits
- **Bot vs user token**: Some operations (like creating DMs) may require specific scopes
