# gws Sheets Sub-Skill

Covers all Google Sheets operations via `gws sheets`. Requires the
`https://www.googleapis.com/auth/spreadsheets` scope (or `spreadsheets.readonly` for read-only).

---

## Helper Commands

### `+read` — Read Values from a Spreadsheet
```bash
# Read a named range
gws sheets +read --spreadsheet SPREADSHEET_ID --range "Sheet1!A1:D10"

# Read entire sheet
gws sheets +read --spreadsheet SPREADSHEET_ID --range Sheet1

# Read a single column
gws sheets +read --spreadsheet SPREADSHEET_ID --range "Sheet1!A:A"

# Read as JSON
gws sheets +read --spreadsheet SPREADSHEET_ID --range "Sheet1!A1:D10" --format json

# Read as CSV
gws sheets +read --spreadsheet SPREADSHEET_ID --range "Sheet1!A1:D10" --format csv

# Extract data with jq
gws sheets +read --spreadsheet SPREADSHEET_ID --range "Sheet1!A1:D10" \
  | jq '.values[]'
```

### `+append` — Append Rows to a Spreadsheet
```bash
# Append a simple row (comma-separated values)
gws sheets +append --spreadsheet SPREADSHEET_ID --values 'Alice,30,Engineering'

# Append multiple columns with different types
gws sheets +append --spreadsheet SPREADSHEET_ID --values '2026-05-20,Report Q1,true,1500.50'

# Append multiple rows (JSON format)
gws sheets +append --spreadsheet SPREADSHEET_ID \
  --json-values '[["Alice","30","Engineering"],["Bob","25","Marketing"]]'

# Append with JSON values (numeric, boolean)
gws sheets +append --spreadsheet SPREADSHEET_ID \
  --json-values '[["Product A", 100, true, 29.99]]'
```

---

## Spreadsheets Resource

### Create & Get Spreadsheets

```bash
# Create a new blank spreadsheet
gws sheets spreadsheets create \
  --json '{"properties": {"title": "My Spreadsheet"}}'

# Create with named sheets
gws sheets spreadsheets create \
  --json '{
    "properties": {"title": "Q1 Report"},
    "sheets": [
      {"properties": {"title": "Summary"}},
      {"properties": {"title": "Raw Data"}}
    ]
  }'

# Get spreadsheet metadata (no grid data)
gws sheets spreadsheets get --params '{"spreadsheetId": "SPREADSHEET_ID"}'

# Get with grid data included
gws sheets spreadsheets get \
  --params '{"spreadsheetId": "SPREADSHEET_ID", "includeGridData": true}'

# Get specific ranges only
gws sheets spreadsheets get \
  --params '{"spreadsheetId": "SPREADSHEET_ID", "ranges": ["Sheet1!A1:D10", "Sheet2!A:B"]}'

# Get sheet ID and properties
gws sheets spreadsheets get --params '{"spreadsheetId": "SPREADSHEET_ID"}' \
  | jq '.sheets[] | {title: .properties.title, sheetId: .properties.sheetId}'
```

### Batch Update (Structural Changes)

```bash
# Add a new sheet tab
gws sheets spreadsheets batchUpdate \
  --params '{"spreadsheetId": "SPREADSHEET_ID"}' \
  --json '{
    "requests": [{
      "addSheet": {
        "properties": {"title": "New Sheet", "index": 1}
      }
    }]
  }'

# Delete a sheet
gws sheets spreadsheets batchUpdate \
  --params '{"spreadsheetId": "SPREADSHEET_ID"}' \
  --json '{"requests": [{"deleteSheet": {"sheetId": SHEET_ID}}]}'

# Rename a sheet
gws sheets spreadsheets batchUpdate \
  --params '{"spreadsheetId": "SPREADSHEET_ID"}' \
  --json '{
    "requests": [{
      "updateSheetProperties": {
        "properties": {"sheetId": SHEET_ID, "title": "Renamed Sheet"},
        "fields": "title"
      }
    }]
  }'

# Duplicate a sheet
gws sheets spreadsheets batchUpdate \
  --params '{"spreadsheetId": "SPREADSHEET_ID"}' \
  --json '{
    "requests": [{
      "duplicateSheet": {
        "sourceSheetId": SOURCE_SHEET_ID,
        "newSheetName": "Sheet Copy"
      }
    }]
  }'

# Freeze rows and columns
gws sheets spreadsheets batchUpdate \
  --params '{"spreadsheetId": "SPREADSHEET_ID"}' \
  --json '{
    "requests": [{
      "updateSheetProperties": {
        "properties": {
          "sheetId": 0,
          "gridProperties": {"frozenRowCount": 1, "frozenColumnCount": 1}
        },
        "fields": "gridProperties.frozenRowCount,gridProperties.frozenColumnCount"
      }
    }]
  }'

# Sort a range
gws sheets spreadsheets batchUpdate \
  --params '{"spreadsheetId": "SPREADSHEET_ID"}' \
  --json '{
    "requests": [{
      "sortRange": {
        "range": {
          "sheetId": 0,
          "startRowIndex": 1,
          "startColumnIndex": 0,
          "endColumnIndex": 4
        },
        "sortSpecs": [{"dimensionIndex": 0, "sortOrder": "ASCENDING"}]
      }
    }]
  }'

# Apply number format to cells
gws sheets spreadsheets batchUpdate \
  --params '{"spreadsheetId": "SPREADSHEET_ID"}' \
  --json '{
    "requests": [{
      "repeatCell": {
        "range": {"sheetId": 0, "startRowIndex": 1, "startColumnIndex": 2, "endColumnIndex": 3},
        "cell": {
          "userEnteredFormat": {
            "numberFormat": {"type": "CURRENCY", "pattern": "$#,##0.00"}
          }
        },
        "fields": "userEnteredFormat.numberFormat"
      }
    }]
  }'

# Merge cells
gws sheets spreadsheets batchUpdate \
  --params '{"spreadsheetId": "SPREADSHEET_ID"}' \
  --json '{
    "requests": [{
      "mergeCells": {
        "range": {"sheetId": 0, "startRowIndex": 0, "endRowIndex": 1, "startColumnIndex": 0, "endColumnIndex": 4},
        "mergeType": "MERGE_ALL"
      }
    }]
  }'
```

---

## Values Resource

### Read Values

```bash
# Get values from a range
gws sheets spreadsheets values get \
  --params '{"spreadsheetId": "SPREADSHEET_ID", "range": "Sheet1!A1:D10"}'

# Get with value render option (FORMATTED_VALUE or UNFORMATTED_VALUE or FORMULA)
gws sheets spreadsheets values get \
  --params '{"spreadsheetId": "SPREADSHEET_ID", "range": "Sheet1!A1:D10", "valueRenderOption": "UNFORMATTED_VALUE"}'

# Batch get multiple ranges
gws sheets spreadsheets values batchGet \
  --params '{"spreadsheetId": "SPREADSHEET_ID", "ranges": ["Sheet1!A1:D10", "Sheet2!A:B"]}'

# Extract just the values array
gws sheets spreadsheets values get \
  --params '{"spreadsheetId": "SPREADSHEET_ID", "range": "Sheet1!A1:D10"}' \
  | jq '.values'

# Get as 2D array and process with jq
gws sheets spreadsheets values get \
  --params '{"spreadsheetId": "SPREADSHEET_ID", "range": "Sheet1!A1:D100"}' \
  | jq '.values | .[] | {name: .[0], age: .[1], dept: .[2]}'
```

### Write Values

```bash
# Write values to a range (USER_ENTERED respects formatting like dates)
gws sheets spreadsheets values update \
  --params '{"spreadsheetId": "SPREADSHEET_ID", "range": "Sheet1!A1", "valueInputOption": "USER_ENTERED"}' \
  --json '{"values": [["Name", "Age", "Department"], ["Alice", 30, "Engineering"]]}'

# Write raw values (RAW — no interpretation)
gws sheets spreadsheets values update \
  --params '{"spreadsheetId": "SPREADSHEET_ID", "range": "Sheet1!A1", "valueInputOption": "RAW"}' \
  --json '{"values": [["=SUM(B2:B10)"]]}'

# Batch write to multiple ranges
gws sheets spreadsheets values batchUpdate \
  --params '{"spreadsheetId": "SPREADSHEET_ID"}' \
  --json '{
    "valueInputOption": "USER_ENTERED",
    "data": [
      {"range": "Sheet1!A1", "values": [["Header1", "Header2"]]},
      {"range": "Sheet2!A1", "values": [["Other data"]]}
    ]
  }'

# Append rows (finds existing table and appends after)
gws sheets spreadsheets values append \
  --params '{"spreadsheetId": "SPREADSHEET_ID", "range": "Sheet1!A1", "valueInputOption": "USER_ENTERED"}' \
  --json '{"values": [["Alice", 30, "Engineering"], ["Bob", 25, "Marketing"]]}'
```

### Clear Values

```bash
# Clear a range
gws sheets spreadsheets values clear \
  --params '{"spreadsheetId": "SPREADSHEET_ID", "range": "Sheet1!A1:D10"}'

# Batch clear multiple ranges
gws sheets spreadsheets values batchClear \
  --params '{"spreadsheetId": "SPREADSHEET_ID"}' \
  --json '{"ranges": ["Sheet1!A1:D10", "Sheet2!A:B"]}'
```

---

## Developer Metadata

```bash
# Create metadata on a spreadsheet
gws sheets spreadsheets developerMetadata create \
  --params '{"spreadsheetId": "SPREADSHEET_ID"}' \
  --json '{
    "requests": [{
      "createDeveloperMetadata": {
        "developerMetadata": {
          "metadataKey": "myKey",
          "metadataValue": "myValue",
          "location": {"spreadsheet": true},
          "visibility": "DOCUMENT"
        }
      }
    }]
  }'

# Get metadata
gws sheets spreadsheets developerMetadata get \
  --params '{"spreadsheetId": "SPREADSHEET_ID", "metadataId": 12345}'
```

---

## Common Recipes

### Read Sheet as JSON Records
```bash
# Read header row + data, then convert to JSON objects
DATA=$(gws sheets spreadsheets values get \
  --params '{"spreadsheetId": "SPREADSHEET_ID", "range": "Sheet1"}' \
  | jq '.values')

echo "$DATA" | jq '
  .[0] as $headers |
  .[1:] |
  map(
    . as $row |
    $headers | to_entries | map(.value as $k | {($k): $row[.key]}) | add
  )
'
```

### Write a CSV File to Sheets
```bash
# Convert CSV to JSON values and write
CSV_DATA=$(cat data.csv | python3 -c "
import sys, csv, json
reader = csv.reader(sys.stdin)
print(json.dumps(list(reader)))
")

gws sheets spreadsheets values update \
  --params '{"spreadsheetId": "SPREADSHEET_ID", "range": "Sheet1!A1", "valueInputOption": "USER_ENTERED"}' \
  --json "{\"values\": $CSV_DATA}"
```

### Create Spreadsheet with Data
```bash
# 1. Create spreadsheet
SHEET_ID=$(gws sheets spreadsheets create \
  --json '{"properties": {"title": "Sales Report 2026"}}' \
  | jq -r '.spreadsheetId')

# 2. Write headers and data
gws sheets spreadsheets values update \
  --params "{\"spreadsheetId\": \"$SHEET_ID\", \"range\": \"Sheet1!A1\", \"valueInputOption\": \"USER_ENTERED\"}" \
  --json '{
    "values": [
      ["Product", "Q1", "Q2", "Q3", "Q4", "Total"],
      ["Widget A", 100, 120, 115, 140, "=SUM(B2:E2)"],
      ["Widget B", 80, 95, 100, 110, "=SUM(B3:E3)"]
    ]
  }'

echo "Spreadsheet ID: $SHEET_ID"
echo "URL: https://docs.google.com/spreadsheets/d/$SHEET_ID"
```

### Append Timestamped Rows (Logging Pattern)
```bash
TIMESTAMP=$(date -u +"%Y-%m-%dT%H:%M:%SZ")
gws sheets +append \
  --spreadsheet SPREADSHEET_ID \
  --values "$TIMESTAMP,Deploy,Success,production"
```

### Copy Data Between Sheets
```bash
# Read from source
VALUES=$(gws sheets spreadsheets values get \
  --params '{"spreadsheetId": "SOURCE_ID", "range": "Sheet1!A1:D100"}' \
  | jq '.values')

# Write to destination
gws sheets spreadsheets values update \
  --params '{"spreadsheetId": "DEST_ID", "range": "Sheet1!A1", "valueInputOption": "USER_ENTERED"}' \
  --json "{\"values\": $VALUES}"
```

---

## A1 Notation Reference

| Notation | Meaning |
|----------|---------|
| `Sheet1!A1` | Single cell A1 on Sheet1 |
| `Sheet1!A1:D10` | Range A1 to D10 on Sheet1 |
| `Sheet1!A:A` | Entire column A |
| `Sheet1!1:1` | Entire row 1 |
| `Sheet1!A1:D` | A1 down to end of col D |
| `Sheet1` | Entire sheet |
| `'My Sheet'!A1:B5` | Sheet with spaces in name |

---

## Gotchas

- **`valueInputOption`**: Always specify in write operations
  - `USER_ENTERED`: Parses as if typed in UI (formulas work, dates parsed)
  - `RAW`: Stores literally (use for formulas you don't want evaluated, or raw strings)
- **`+read` helper**: Uses `+read` which defaults to `USER_ENTERED` rendering
- **Sheet names with spaces**: Wrap in single quotes in A1 notation: `'My Sheet'!A1:D10`
- **Spreadsheet ID**: Extract from URL: `https://docs.google.com/spreadsheets/d/SPREADSHEET_ID/edit`
- **Sheet ID vs Spreadsheet ID**: `spreadsheetId` is the document, `sheetId` is an integer identifying a tab
- **`batchUpdate`**: Used for structural changes (add/delete sheets, formatting, sorting)
- **`values.batchUpdate`**: Used for writing data to multiple ranges in one call
