# gws Tasks Sub-Skill

Covers Google Tasks operations via `gws tasks`. Requires the `https://www.googleapis.com/auth/tasks` scope (or `tasks.readonly`).

---

## Task Lists (`gws tasklists`)

A user can have multiple task lists. The default task list is usually `@default`.

### List Task Lists
```bash
# List all task lists
gws tasklists list

# Get names and IDs of task lists
gws tasklists list | jq -r '.items[] | "\(.id)\t\(.title)"'
```

### Get a Task List
```bash
gws tasklists get --params '{"tasklist": "TASKLIST_ID"}'
```

### Create a Task List
```bash
gws tasklists insert --json '{"title": "My New Task List"}'
```

### Update a Task List
```bash
gws tasklists patch \
  --params '{"tasklist": "TASKLIST_ID"}' \
  --json '{"title": "Updated Task List Name"}'
```

### Delete a Task List
```bash
gws tasklists delete --params '{"tasklist": "TASKLIST_ID"}' --dry-run
gws tasklists delete --params '{"tasklist": "TASKLIST_ID"}'
```

---

## Tasks (`gws tasks`)

All task operations require a `tasklist` ID (e.g., `@default` or a specific list ID).

### List Tasks
```bash
# List tasks in the default list
gws tasks list --params '{"tasklist": "@default"}'

# List all tasks (including completed ones, which are excluded by default)
gws tasks list --params '{"tasklist": "@default", "showCompleted": true}'

# List hidden tasks (completed tasks that have been cleared)
gws tasks list --params '{"tasklist": "@default", "showHidden": true}'

# Filter tasks by status (needsAction, completed)
gws tasks list --params '{"tasklist": "@default", "showCompleted": true}' \
  | jq '.items[] | select(.status == "needsAction")'
```

### Get a Task
```bash
gws tasks get --params '{"tasklist": "@default", "task": "TASK_ID"}'
```

### Create a Task
```bash
# Create a basic task
gws tasks insert \
  --params '{"tasklist": "@default"}' \
  --json '{"title": "Buy groceries"}'

# Create a task with notes and a due date (due date must be RFC 3339 formatted)
gws tasks insert \
  --params '{"tasklist": "@default"}' \
  --json '{
    "title": "Submit Q1 Report",
    "notes": "Include the financial summaries from Bob",
    "due": "2026-06-01T17:00:00Z"
  }'
```

### Update a Task
```bash
# Update title or notes (patch semantics)
gws tasks patch \
  --params '{"tasklist": "@default", "task": "TASK_ID"}' \
  --json '{"notes": "Updated notes"}'

# Mark task as completed
gws tasks patch \
  --params '{"tasklist": "@default", "task": "TASK_ID"}' \
  --json '{"status": "completed", "completed": "2026-05-20T12:00:00Z"}'

# Mark task as needing action (reopen)
gws tasks patch \
  --params '{"tasklist": "@default", "task": "TASK_ID"}' \
  --json '{"status": "needsAction", "completed": null}'
```

### Move a Task
Move a task to another position (e.g., under a parent task to make it a subtask).
```bash
# Make a task a subtask of PARENT_TASK_ID
gws tasks move \
  --params '{"tasklist": "@default", "task": "TASK_ID", "parent": "PARENT_TASK_ID"}'

# Move a task to the top of the list
gws tasks move \
  --params '{"tasklist": "@default", "task": "TASK_ID"}'
```

### Delete / Clear Tasks
```bash
# Delete a task permanently (dry-run first!)
gws tasks delete --params '{"tasklist": "@default", "task": "TASK_ID"}' --dry-run
gws tasks delete --params '{"tasklist": "@default", "task": "TASK_ID"}'

# Clear all completed tasks from a list (marks them as hidden)
gws tasks clear --params '{"tasklist": "@default"}'
```

---

## Common Recipes

### List Open Tasks as Markdown Checklist
```bash
gws tasks list --params '{"tasklist": "@default"}' \
  | jq -r '.items[] | select(.status == "needsAction") | "- [ ] \(.title) \((if .notes then "\n  > " + .notes else "" end))"'
```

### Import Tasks from a Text File
```bash
while read -r task_title; do
  if [ -n "$task_title" ]; then
    echo "Creating task: $task_title"
    gws tasks insert --params '{"tasklist": "@default"}' --json "{\"title\": \"$task_title\"}" > /dev/null
  fi
done < tasks.txt
```

---

## Gotchas

- **`due` date format**: The due date must be an RFC 3339 timestamp (e.g., `2026-06-01T00:00:00.000Z`). The timezone must be specified (usually UTC `Z`).
- **`completed` field**: When updating a task status to `"completed"`, you should also supply the `"completed"` field with the completion timestamp.
- **Assigned Tasks**: Tasks assigned from Google Docs or Chat spaces cannot be created or inserted via the public Tasks API. They must be created directly in Docs or Chat.
- **Pagination**: The tasks list output is paginated if you have many tasks. Use `--page-all` or pass the `pageToken` parameter for multi-page retrieval.
