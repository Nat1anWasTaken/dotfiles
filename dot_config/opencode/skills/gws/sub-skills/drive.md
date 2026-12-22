# gws Drive Sub-Skill

Covers all Google Drive operations via `gws drive`. Requires at minimum the
`https://www.googleapis.com/auth/drive` scope (or `drive.readonly` for read-only).

---

## Helper Commands

### `+upload` — Upload a File
```bash
# Upload to My Drive root (MIME type auto-detected from extension)
gws drive +upload ./report.pdf

# Upload with a custom name
gws drive +upload ./data.csv --name 'Sales Data Q1.csv'

# Upload to a specific folder
gws drive +upload ./report.pdf --parent FOLDER_ID

# Upload and capture the resulting file ID
FILE_ID=$(gws drive +upload ./report.pdf | jq -r '.id')
echo "Uploaded: $FILE_ID"
```

---

## Files (`gws drive files`)

### List Files
```bash
# List all files (default: excludes trashed)
gws drive files list

# Paginate with specific page size
gws drive files list --params '{"pageSize": 50}'

# List files in a specific folder
gws drive files list --params '{"q": "\"FOLDER_ID\" in parents and trashed=false"}'

# List only Google Docs
gws drive files list --params '{"q": "mimeType=\"application/vnd.google-apps.document\""}'

# List only folders
gws drive files list --params '{"q": "mimeType=\"application/vnd.google-apps.folder\" and trashed=false"}'

# Search by name
gws drive files list --params '{"q": "name contains \"report\" and trashed=false"}'

# Specific fields only (faster)
gws drive files list --params '{"fields": "files(id,name,mimeType,modifiedTime)", "pageSize": 20}'

# Include shared drives
gws drive files list --params '{
  "includeItemsFromAllDrives": true,
  "supportsAllDrives": true,
  "corpora": "allDrives"
}'

# List recently modified files
gws drive files list --params '{"orderBy": "modifiedTime desc", "pageSize": 10}'

# List all files with pagination
gws drive files list --page-all --page-limit 20

# Output as table
gws drive files list --format table

# Get as CSV
gws drive files list --format csv > drive_files.csv
```

### Get File Metadata
```bash
# Get file metadata
gws drive files get --params '{"fileId": "FILE_ID"}'

# Get specific fields
gws drive files get --params '{"fileId": "FILE_ID", "fields": "id,name,size,mimeType,webViewLink,parents"}'

# Get with all metadata
gws drive files get --params '{"fileId": "FILE_ID", "fields": "*"}'

# Supports all drives
gws drive files get --params '{"fileId": "FILE_ID", "supportsAllDrives": true}'
```

### Download File Content
```bash
# Download a binary file (PDF, image, etc.)
gws drive files get --params '{"fileId": "FILE_ID", "alt": "media"}' --output ./downloaded.pdf

# Download with supports all drives
gws drive files get \
  --params '{"fileId": "FILE_ID", "alt": "media", "supportsAllDrives": true}' \
  --output ./file.pdf
```

### Export Google Workspace Files
```bash
# Export Google Doc as PDF
gws drive files export \
  --params '{"fileId": "DOC_ID", "mimeType": "application/pdf"}' \
  --output ./doc.pdf

# Export Google Doc as DOCX
gws drive files export \
  --params '{"fileId": "DOC_ID", "mimeType": "application/vnd.openxmlformats-officedocument.wordprocessingml.document"}' \
  --output ./doc.docx

# Export Google Sheet as XLSX
gws drive files export \
  --params '{"fileId": "SHEET_ID", "mimeType": "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"}' \
  --output ./sheet.xlsx

# Export Google Sheet as CSV
gws drive files export \
  --params '{"fileId": "SHEET_ID", "mimeType": "text/csv"}' \
  --output ./sheet.csv

# Export Slides as PPTX
gws drive files export \
  --params '{"fileId": "SLIDES_ID", "mimeType": "application/vnd.openxmlformats-officedocument.presentationml.presentation"}' \
  --output ./slides.pptx
```

### Create Files and Folders
```bash
# Create a folder
gws drive files create \
  --json '{"name": "My New Folder", "mimeType": "application/vnd.google-apps.folder"}'

# Create folder inside another folder
gws drive files create \
  --json '{"name": "Subfolder", "mimeType": "application/vnd.google-apps.folder", "parents": ["PARENT_FOLDER_ID"]}'

# Create an empty Google Doc
gws drive files create \
  --json '{"name": "My Document", "mimeType": "application/vnd.google-apps.document"}'

# Create an empty Google Sheet
gws drive files create \
  --json '{"name": "My Spreadsheet", "mimeType": "application/vnd.google-apps.spreadsheet"}'

# Upload a file with content
gws drive files create \
  --json '{"name": "data.csv"}' \
  --upload ./data.csv \
  --upload-content-type text/csv

# Upload and place in folder
gws drive files create \
  --json '{"name": "report.pdf", "parents": ["FOLDER_ID"]}' \
  --upload ./report.pdf
```

### Update File Metadata or Content
```bash
# Rename a file
gws drive files update \
  --params '{"fileId": "FILE_ID"}' \
  --json '{"name": "New Name.pdf"}'

# Move a file to a different folder
gws drive files update \
  --params '{"fileId": "FILE_ID", "addParents": "NEW_FOLDER_ID", "removeParents": "OLD_FOLDER_ID"}'

# Replace file content
gws drive files update \
  --params '{"fileId": "FILE_ID"}' \
  --upload ./updated.pdf

# Update metadata + content
gws drive files update \
  --params '{"fileId": "FILE_ID"}' \
  --json '{"name": "Updated Report.pdf"}' \
  --upload ./updated_report.pdf
```

### Copy a File
```bash
# Copy a file
gws drive files copy \
  --params '{"fileId": "FILE_ID"}' \
  --json '{"name": "Copy of Report"}'

# Copy to a specific folder
gws drive files copy \
  --params '{"fileId": "FILE_ID"}' \
  --json '{"name": "Copy of Report", "parents": ["FOLDER_ID"]}'
```

### Delete / Trash Files
```bash
# Move to trash (recoverable)
# Note: Drive v3 does not have a dedicated "trash" method; use update with trashed=true
gws drive files update \
  --params '{"fileId": "FILE_ID"}' \
  --json '{"trashed": true}'

# Permanently delete (irreversible — always dry-run first!)
gws drive files delete --params '{"fileId": "FILE_ID"}' --dry-run
gws drive files delete --params '{"fileId": "FILE_ID"}'

# Empty trash
gws drive files emptyTrash --dry-run
gws drive files emptyTrash
```

### Watch for Changes
```bash
# Subscribe to changes on a file
gws drive files watch \
  --params '{"fileId": "FILE_ID"}' \
  --json '{"id": "CHANNEL_ID", "type": "web_hook", "address": "https://your-webhook-url.com"}'
```

---

## Permissions (`gws drive permissions`)

### List Permissions
```bash
gws drive permissions list --params '{"fileId": "FILE_ID"}'
gws drive permissions list --params '{"fileId": "FILE_ID", "fields": "permissions(id,role,type,emailAddress)"}'
```

### Share a File
```bash
# Share with a user (reader)
gws drive permissions create \
  --params '{"fileId": "FILE_ID"}' \
  --json '{"role": "reader", "type": "user", "emailAddress": "alice@example.com"}'

# Share with a user (writer/editor)
gws drive permissions create \
  --params '{"fileId": "FILE_ID"}' \
  --json '{"role": "writer", "type": "user", "emailAddress": "bob@example.com"}'

# Share with everyone in a domain
gws drive permissions create \
  --params '{"fileId": "FILE_ID"}' \
  --json '{"role": "reader", "type": "domain", "domain": "example.com"}'

# Make publicly accessible (anyone with link can view)
gws drive permissions create \
  --params '{"fileId": "FILE_ID"}' \
  --json '{"role": "reader", "type": "anyone"}'

# Share with sendNotificationEmail
gws drive permissions create \
  --params '{"fileId": "FILE_ID", "sendNotificationEmail": true}' \
  --json '{"role": "writer", "type": "user", "emailAddress": "alice@example.com"}'
```

### Update Permission
```bash
# Change role from reader to writer
gws drive permissions update \
  --params '{"fileId": "FILE_ID", "permissionId": "PERM_ID"}' \
  --json '{"role": "writer"}'
```

### Remove Permission
```bash
gws drive permissions delete \
  --params '{"fileId": "FILE_ID", "permissionId": "PERM_ID"}' \
  --dry-run

gws drive permissions delete \
  --params '{"fileId": "FILE_ID", "permissionId": "PERM_ID"}'
```

---

## Shared Drives (`gws drive drives`)

```bash
# List shared drives
gws drive drives list

# Create a shared drive
gws drive drives create \
  --params '{"requestId": "unique-request-id"}' \
  --json '{"name": "Team Drive"}'

# Get shared drive info
gws drive drives get --params '{"driveId": "DRIVE_ID"}'

# Update shared drive
gws drive drives update \
  --params '{"driveId": "DRIVE_ID"}' \
  --json '{"name": "Updated Drive Name"}'

# List files in a shared drive
gws drive files list --params '{
  "driveId": "DRIVE_ID",
  "corpora": "drive",
  "includeItemsFromAllDrives": true,
  "supportsAllDrives": true
}'
```

---

## Revisions (`gws drive revisions`)

```bash
# List revisions of a file
gws drive revisions list --params '{"fileId": "FILE_ID"}'

# Get a specific revision
gws drive revisions get --params '{"fileId": "FILE_ID", "revisionId": "REV_ID"}'

# Download a specific revision
gws drive revisions get \
  --params '{"fileId": "FILE_ID", "revisionId": "REV_ID", "alt": "media"}' \
  --output ./revision.pdf
```

---

## Comments & Replies

```bash
# List comments on a file
gws drive comments list --params '{"fileId": "FILE_ID", "fields": "*"}'

# Add a comment
gws drive comments create \
  --params '{"fileId": "FILE_ID"}' \
  --json '{"content": "This needs review."}'

# Reply to a comment
gws drive replies create \
  --params '{"fileId": "FILE_ID", "commentId": "COMMENT_ID"}' \
  --json '{"content": "Fixed in v2."}'

# Resolve a comment
gws drive comments update \
  --params '{"fileId": "FILE_ID", "commentId": "COMMENT_ID"}' \
  --json '{"resolved": true}'
```

---

## Changes (Watch for Drive Changes)

```bash
# Get the current start page token
gws drive changes getStartPageToken

# List changes since a page token
gws drive changes list \
  --params '{"pageToken": "PAGE_TOKEN", "includeItemsFromAllDrives": true, "supportsAllDrives": true}'
```

---

## Drive MIME Types Reference

| MIME Type | Description |
|-----------|-------------|
| `application/vnd.google-apps.folder` | Folder |
| `application/vnd.google-apps.document` | Google Docs |
| `application/vnd.google-apps.spreadsheet` | Google Sheets |
| `application/vnd.google-apps.presentation` | Google Slides |
| `application/vnd.google-apps.form` | Google Forms |
| `application/vnd.google-apps.drawing` | Google Drawings |
| `application/vnd.google-apps.script` | Google Apps Script |
| `application/pdf` | PDF |
| `text/csv` | CSV |
| `image/jpeg` | JPEG image |
| `image/png` | PNG image |

---

## Common Recipes

### Find All Shared Files
```bash
gws drive files list \
  --params '{"q": "sharedWithMe=true", "fields": "files(id,name,owners,sharingUser)"}' \
  --page-all
```

### Find Large Files
```bash
gws drive files list \
  --params '{"fields": "files(id,name,size)", "pageSize": 100}' \
  --page-all \
  | jq -s 'map(.files[]) | sort_by(-.size | tonumber) | .[:10]'
```

### Bulk Download Folder Contents
```bash
FOLDER_ID="YOUR_FOLDER_ID"
IDS=$(gws drive files list \
  --params "{\"q\": \"\\\"$FOLDER_ID\\\" in parents and trashed=false\", \"fields\": \"files(id,name)\"}" \
  | jq -r '.files[] | "\(.id) \(.name)"')

while IFS=' ' read -r id name; do
  echo "Downloading $name..."
  gws drive files get --params "{\"fileId\": \"$id\", \"alt\": \"media\"}" --output "./$name"
done <<< "$IDS"
```

### Recursively List Folder Tree
```bash
# Function to list folder contents
list_folder() {
  local folder_id="$1"
  gws drive files list \
    --params "{\"q\": \"\\\"$folder_id\\\" in parents and trashed=false\", \"fields\": \"files(id,name,mimeType)\"}" \
    | jq -r '.files[] | "\(.mimeType) \(.id) \(.name)"'
}

list_folder "FOLDER_ID"
```

---

## Gotchas

- **`supportsAllDrives: true`** is required when working with files in Shared Drives
- **`corpora`**: Use `"user"` (default), `"drive"` (shared drive), or `"allDrives"`
- **Drive query syntax**: `"FOLDER_ID" in parents` needs the folder ID in double-quotes (escaped in JSON)
- **Export**: Google Workspace files (Docs, Sheets) cannot be downloaded directly — use `files.export`
- **`alt: "media"`**: Required in `files.get` params to download file content instead of metadata
- **Upload helper vs raw API**: `+upload` is easier; `files.create` with `--upload` gives more control
- **File IDs**: Extract from URLs like `https://drive.google.com/file/d/FILE_ID/view`
- **Folder IDs**: Extract from URLs like `https://drive.google.com/drive/folders/FOLDER_ID`
