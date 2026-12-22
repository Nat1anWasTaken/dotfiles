# gws Docs Sub-Skill

Covers Google Docs operations via `gws docs`. Requires the
`https://www.googleapis.com/auth/documents` scope (or `documents.readonly`).

---

## Helper Commands

### `+write` — Append Text to a Document
```bash
# Append plain text
gws docs +write --document DOC_ID --text 'Hello, world!'

# Append a paragraph
gws docs +write --document DOC_ID --text 'This is a new paragraph.'

# Append multiline text (use $'...' for newlines)
gws docs +write --document DOC_ID --text $'Line 1\nLine 2\nLine 3'

# Append from variable
CONTENT="Meeting Notes $(date +%Y-%m-%d)"
gws docs +write --document DOC_ID --text "$CONTENT"

# Dry run
gws docs +write --document DOC_ID --text 'Test content' --dry-run
```

> **Note**: `+write` inserts at the end of the document body. For rich formatting, use the raw `batchUpdate` API.

---

## Documents Resource (`gws docs documents`)

### Get a Document

```bash
# Get full document content
gws docs documents get --params '{"documentId": "DOC_ID"}'

# Get specific fields (faster)
gws docs documents get \
  --params '{"documentId": "DOC_ID", "fields": "title,body"}' \
  | jq '.title'

# Extract all text content
gws docs documents get --params '{"documentId": "DOC_ID"}' \
  | jq -r '[.body.content[].paragraph?.elements[]?.textRun?.content // ""] | join("")'

# Get document title
gws docs documents get --params '{"documentId": "DOC_ID"}' | jq -r '.title'

# Get document revision ID (for conditional updates)
gws docs documents get --params '{"documentId": "DOC_ID"}' | jq -r '.revisionId'
```

### Create a Document

```bash
# Create blank document
gws docs documents create --json '{"title": "My New Document"}'

# Create and capture ID
DOC_ID=$(gws docs documents create \
  --json '{"title": "Meeting Notes 2026-06-01"}' \
  | jq -r '.documentId')
echo "https://docs.google.com/document/d/$DOC_ID/edit"
```

### Batch Update (Rich Editing)

The `batchUpdate` API is the primary way to insert/format content in Docs. Each request is an operation object.

#### Insert Text
```bash
# Insert text at the end of the document body
# First get the document to find the end index
END_INDEX=$(gws docs documents get \
  --params '{"documentId": "DOC_ID"}' \
  | jq '.body.content[-1].endIndex - 1')

gws docs documents batchUpdate \
  --params '{"documentId": "DOC_ID"}' \
  --json "{
    \"requests\": [{
      \"insertText\": {
        \"location\": {\"index\": $END_INDEX},
        \"text\": \"New content here\\n\"
      }
    }]
  }"
```

#### Insert Paragraph with Heading Style
```bash
gws docs documents batchUpdate \
  --params '{"documentId": "DOC_ID"}' \
  --json '{
    "requests": [
      {
        "insertText": {
          "location": {"index": 1},
          "text": "Chapter 1: Introduction\n"
        }
      },
      {
        "updateParagraphStyle": {
          "range": {"startIndex": 1, "endIndex": 25},
          "paragraphStyle": {"namedStyleType": "HEADING_1"},
          "fields": "namedStyleType"
        }
      }
    ]
  }'
```

#### Apply Text Formatting (Bold, Italic, Color)
```bash
gws docs documents batchUpdate \
  --params '{"documentId": "DOC_ID"}' \
  --json '{
    "requests": [{
      "updateTextStyle": {
        "range": {"startIndex": 10, "endIndex": 20},
        "textStyle": {
          "bold": true,
          "italic": false,
          "foregroundColor": {
            "color": {"rgbColor": {"red": 0.8, "green": 0.0, "blue": 0.0}}
          }
        },
        "fields": "bold,italic,foregroundColor"
      }
    }]
  }'
```

#### Delete Content
```bash
gws docs documents batchUpdate \
  --params '{"documentId": "DOC_ID"}' \
  --json '{
    "requests": [{
      "deleteContentRange": {
        "range": {"startIndex": 5, "endIndex": 15}
      }
    }]
  }'
```

#### Replace All Text (Find & Replace)
```bash
gws docs documents batchUpdate \
  --params '{"documentId": "DOC_ID"}' \
  --json '{
    "requests": [{
      "replaceAllText": {
        "containsText": {"text": "{{PLACEHOLDER}}", "matchCase": false},
        "replaceText": "Actual Value"
      }
    }]
  }'
```

#### Insert an Image
```bash
gws docs documents batchUpdate \
  --params '{"documentId": "DOC_ID"}' \
  --json '{
    "requests": [{
      "insertInlineImage": {
        "location": {"index": 1},
        "uri": "https://example.com/image.png",
        "objectSize": {
          "height": {"magnitude": 200, "unit": "PT"},
          "width": {"magnitude": 300, "unit": "PT"}
        }
      }
    }]
  }'
```

#### Insert a Table
```bash
gws docs documents batchUpdate \
  --params '{"documentId": "DOC_ID"}' \
  --json '{
    "requests": [{
      "insertTable": {
        "rows": 3,
        "columns": 4,
        "location": {"index": 1}
      }
    }]
  }'
```

---

## Document Templates Pattern

Use `replaceAllText` requests to implement a simple template system:

```bash
# 1. Create doc from a template (copy via Drive)
DOC_ID=$(gws drive files copy \
  --params '{"fileId": "TEMPLATE_DOC_ID"}' \
  --json '{"name": "Report 2026-06-01"}' \
  | jq -r '.id')

# 2. Fill in placeholders
gws docs documents batchUpdate \
  --params '{"documentId": "'"$DOC_ID"'"}' \
  --json '{
    "requests": [
      {"replaceAllText": {"containsText": {"text": "{{DATE}}"}, "replaceText": "June 1, 2026"}},
      {"replaceAllText": {"containsText": {"text": "{{AUTHOR}}"}, "replaceText": "Alice"}},
      {"replaceAllText": {"containsText": {"text": "{{TITLE}}"}, "replaceText": "Q2 Report"}}
    ]
  }'

echo "https://docs.google.com/document/d/$DOC_ID/edit"
```

---

## Common Recipes

### Extract All Text from a Document
```bash
gws docs documents get --params '{"documentId": "DOC_ID"}' \
  | jq -r '
    [.body.content[] |
      .paragraph?.elements[]?.textRun?.content // empty
    ] | join("")
  '
```

### Create a Meeting Notes Document
```bash
DATE=$(date +%Y-%m-%d)
DOC_ID=$(gws docs documents create \
  --json "{\"title\": \"Meeting Notes ${DATE}\"}" \
  | jq -r '.documentId')

# Write initial structure
gws docs +write --document "$DOC_ID" \
  --text $"Attendees:\n\nAgenda:\n\nAction Items:\n\nNotes:\n"

echo "https://docs.google.com/document/d/$DOC_ID/edit"
```

### Append Daily Journal Entry
```bash
ENTRY="$(date '+%Y-%m-%d %H:%M'): Completed feature X deployment."
gws docs +write --document "JOURNAL_DOC_ID" --text "$ENTRY"$'\n'
```

### Read Doc and Summarize Structure
```bash
gws docs documents get --params '{"documentId": "DOC_ID"}' | jq '
  .body.content[] |
  select(.paragraph != null) |
  {
    style: .paragraph.paragraphStyle.namedStyleType,
    text: (.paragraph.elements[0].textRun.content // "")
  } |
  select(.style | startswith("HEADING"))
'
```

---

## Document Structure Reference

A Google Doc's body is a list of `StructuralElement` objects:

```json
{
  "body": {
    "content": [
      {
        "startIndex": 1,
        "endIndex": 20,
        "paragraph": {
          "elements": [
            {
              "textRun": {
                "content": "Hello, world!\n",
                "textStyle": { "bold": false }
              }
            }
          ],
          "paragraphStyle": {
            "namedStyleType": "NORMAL_TEXT"
          }
        }
      }
    ]
  }
}
```

**Named Style Types**: `NORMAL_TEXT`, `HEADING_1` through `HEADING_6`, `TITLE`, `SUBTITLE`

---

## Gotchas

- **Document ID**: From URL `https://docs.google.com/document/d/DOC_ID/edit`
- **Index 1**: All inserts start at index 1 (index 0 is before the document body)
- **`+write`**: Inserts at the very end — great for append logs, not for structured documents
- **`replaceAllText`**: Best approach for template-filling; processes the whole doc at once
- **Batch requests are atomic**: If any request fails, none are applied
- **Rich formatting requires batchUpdate**: Bold, colors, headings, tables — all need `batchUpdate`
- **Sharing**: Create the doc, then use `gws drive permissions create` to share it
