# gws Workflows Sub-Skill

Covers the cross-service productivity workflows via `gws workflow` (alias: `gws wf`). These helpers combine functionalities from several Workspace services.

---

## Workflow Helpers

### `+standup-report` — Daily Agenda + Open Tasks
Combines today's calendar events across all calendars with the open tasks in your Google Tasks lists to output a standup report.
```bash
# Get summary in default format (usually JSON)
gws workflow +standup-report

# Print as a nice table
gws workflow +standup-report --format table
```

### `+weekly-digest` — Weekly Digest
Provides a weekly productivity summary: your meetings for the current week and the number of unread emails in your inbox.
```bash
# Get summary
gws workflow +weekly-digest

# Print as table
gws workflow +weekly-digest --format table
```

### `+meeting-prep` — Meeting Preparation
Fetches the details of your next upcoming meeting, showing its agenda description, attendees, and any files linked to the calendar event.
```bash
# Get prep details for next meeting on primary calendar
gws workflow +meeting-prep

# Specific calendar ID
gws workflow +meeting-prep --calendar Work
```

### `+email-to-task` — Convert Email to Task
Converts a Gmail message (using its message ID) into a Google Tasks item, automatically setting the email subject as the task title and the email snippet/body as the task note.
```bash
# Convert a message and insert it into the default task list
gws workflow +email-to-task --message-id MESSAGE_ID

# Convert a message and insert it into a specific task list
gws workflow +email-to-task --message-id MESSAGE_ID --tasklist TASKLIST_ID
```

### `+file-announce` — Announce File in Chat
Announces a Google Drive file in a Chat space, fetching the file name and building a formatted Chat announcement with a web link to the file.
```bash
# Send basic announcement
gws workflow +file-announce --file-id FILE_ID --space spaces/SPACE_ID

# Send announcement with a custom message
gws workflow +file-announce \
  --file-id FILE_ID \
  --space spaces/SPACE_ID \
  --message 'Hey team, here is the new marketing deck:'
```

---

## Combining Helpers (Advanced Recipes)

### Automation Script: Process Unread Actionable Emails to Tasks
Finds all unread emails with a specific label (like `Action`) and converts them into task list items:
```bash
# Get IDs of unread messages labeled 'Action'
IDS=$(gws gmail +triage --query "label:Action is:unread" --format json | jq -r '.[].id')

for id in $IDS; do
  echo "Converting email $id to task..."
  gws workflow +email-to-task --message-id "$id"
  
  # Optional: Remove unread flag or add 'processed' label
  gws gmail users messages modify \
    --params "{\"userId\": \"me\", \"id\": \"$id\"}" \
    --json '{"removeLabelIds": ["UNREAD"]}' > /dev/null
done
```

### Automation Script: Upload & Announce Report
Ideal for CI/CD or reporting scripts:
```bash
# 1. Upload report to Drive and get file ID
FILE_ID=$(gws drive +upload ./report.pdf --parent FOLDER_ID | jq -r '.id')

# 2. Announce file in chat
gws workflow +file-announce \
  --file-id "$FILE_ID" \
  --space spaces/SPACE_ID \
  --message "Weekly report is ready for review!"
```
