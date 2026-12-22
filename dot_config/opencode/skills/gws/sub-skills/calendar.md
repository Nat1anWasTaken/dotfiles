# gws Calendar Sub-Skill

Covers all Google Calendar operations via `gws calendar`. Requires the
`https://www.googleapis.com/auth/calendar` scope (or `calendar.readonly` for read-only).

---

## Helper Commands

### `+agenda` — View Upcoming Events
```bash
# Default: next 7 days across all calendars
gws calendar +agenda

# Today's events only
gws calendar +agenda --today

# Tomorrow's events
gws calendar +agenda --tomorrow

# This week's events
gws calendar +agenda --week

# Custom number of days ahead
gws calendar +agenda --days 3
gws calendar +agenda --days 14

# Filter to specific calendar
gws calendar +agenda --calendar 'Work'
gws calendar +agenda --calendar 'primary'
gws calendar +agenda --calendar 'CALENDAR_ID'

# With timezone override
gws calendar +agenda --today --timezone America/New_York
gws calendar +agenda --week --timezone Asia/Taipei

# Output as table (default for +agenda)
gws calendar +agenda --today --format table

# Output as JSON for processing
gws calendar +agenda --week --format json | jq '.[] | {summary, start, end}'

# Get just event titles
gws calendar +agenda --today --format json | jq -r '.[].summary'
```

### `+insert` — Create a New Event
```bash
# Basic event
gws calendar +insert \
  --summary 'Team Standup' \
  --start '2026-06-01T09:00:00+08:00' \
  --end '2026-06-01T09:30:00+08:00'

# With location
gws calendar +insert \
  --summary 'Lunch Meeting' \
  --start '2026-06-01T12:00:00+08:00' \
  --end '2026-06-01T13:00:00+08:00' \
  --location 'Conference Room B'

# With description
gws calendar +insert \
  --summary 'Q1 Review' \
  --start '2026-06-01T14:00:00+08:00' \
  --end '2026-06-01T16:00:00+08:00' \
  --description 'Review Q1 OKRs and discuss Q2 goals'

# With attendees
gws calendar +insert \
  --summary 'Design Review' \
  --start '2026-06-02T10:00:00+08:00' \
  --end '2026-06-02T11:00:00+08:00' \
  --attendee alice@example.com \
  --attendee bob@example.com

# With Google Meet video link
gws calendar +insert \
  --summary 'Remote Standup' \
  --start '2026-06-02T09:00:00+08:00' \
  --end '2026-06-02T09:30:00+08:00' \
  --meet

# On a specific calendar
gws calendar +insert \
  --summary 'OOO' \
  --start '2026-06-10T00:00:00+08:00' \
  --end '2026-06-10T23:59:59+08:00' \
  --calendar 'CALENDAR_ID'

# Full event (all options)
gws calendar +insert \
  --summary 'Product Launch' \
  --start '2026-07-01T10:00:00+08:00' \
  --end '2026-07-01T11:00:00+08:00' \
  --location 'Main Hall' \
  --description 'Official product launch event' \
  --attendee alice@example.com \
  --attendee bob@example.com \
  --meet

# Dry run (validate without creating)
gws calendar +insert \
  --summary 'Test Event' \
  --start '2026-06-01T10:00:00+08:00' \
  --end '2026-06-01T11:00:00+08:00' \
  --dry-run
```

---

## Events Resource (`gws calendar events`)

### List Events
```bash
# List events on primary calendar
gws calendar events list --params '{"calendarId": "primary"}'

# Events within a time range
gws calendar events list --params '{
  "calendarId": "primary",
  "timeMin": "2026-06-01T00:00:00Z",
  "timeMax": "2026-06-30T23:59:59Z"
}'

# Order by start time
gws calendar events list --params '{
  "calendarId": "primary",
  "orderBy": "startTime",
  "singleEvents": true,
  "timeMin": "2026-06-01T00:00:00Z"
}'

# Search events by text
gws calendar events list --params '{"calendarId": "primary", "q": "standup"}'

# Upcoming events (after now)
NOW=$(date -u +"%Y-%m-%dT%H:%M:%SZ")
gws calendar events list --params "{
  \"calendarId\": \"primary\",
  \"timeMin\": \"$NOW\",
  \"singleEvents\": true,
  \"orderBy\": \"startTime\",
  \"maxResults\": 10
}"

# Get events with specific fields
gws calendar events list \
  --params '{"calendarId": "primary", "fields": "items(id,summary,start,end,attendees)"}' \
  | jq '.items[] | {summary, start: .start.dateTime}'

# List events across all calendars
gws calendar calendarList list | jq -r '.items[].id' | while read cal_id; do
  echo "=== Calendar: $cal_id ==="
  gws calendar events list \
    --params "{\"calendarId\": \"$cal_id\", \"timeMin\": \"$(date -u +%Y-%m-%dT%H:%M:%SZ)\", \"maxResults\": 5, \"singleEvents\": true, \"orderBy\": \"startTime\"}" \
    2>/dev/null | jq '.items[]? | {summary, start: (.start.dateTime // .start.date)}'
done
```

### Get a Specific Event
```bash
gws calendar events get --params '{"calendarId": "primary", "eventId": "EVENT_ID"}'
```

### Create Events (Raw API)
```bash
# Basic event
gws calendar events insert \
  --params '{"calendarId": "primary"}' \
  --json '{
    "summary": "Team Meeting",
    "start": {"dateTime": "2026-06-01T10:00:00+08:00", "timeZone": "Asia/Taipei"},
    "end": {"dateTime": "2026-06-01T11:00:00+08:00", "timeZone": "Asia/Taipei"}
  }'

# All-day event
gws calendar events insert \
  --params '{"calendarId": "primary"}' \
  --json '{
    "summary": "Company Holiday",
    "start": {"date": "2026-07-04"},
    "end": {"date": "2026-07-05"}
  }'

# Recurring event (weekly standup)
gws calendar events insert \
  --params '{"calendarId": "primary"}' \
  --json '{
    "summary": "Weekly Standup",
    "start": {"dateTime": "2026-06-02T09:00:00+08:00", "timeZone": "Asia/Taipei"},
    "end": {"dateTime": "2026-06-02T09:30:00+08:00", "timeZone": "Asia/Taipei"},
    "recurrence": ["RRULE:FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR"],
    "attendees": [
      {"email": "alice@example.com"},
      {"email": "bob@example.com"}
    ]
  }'

# Event with reminder
gws calendar events insert \
  --params '{"calendarId": "primary"}' \
  --json '{
    "summary": "Important Deadline",
    "start": {"dateTime": "2026-06-15T14:00:00+08:00"},
    "end": {"dateTime": "2026-06-15T15:00:00+08:00"},
    "reminders": {
      "useDefault": false,
      "overrides": [
        {"method": "popup", "minutes": 60},
        {"method": "email", "minutes": 1440}
      ]
    }
  }'

# Event with Google Meet
gws calendar events insert \
  --params '{"calendarId": "primary"}' \
  --json '{
    "summary": "Video Call",
    "start": {"dateTime": "2026-06-01T10:00:00+08:00"},
    "end": {"dateTime": "2026-06-01T11:00:00+08:00"},
    "conferenceData": {
      "createRequest": {
        "requestId": "unique-id-123",
        "conferenceSolutionKey": {"type": "hangoutsMeet"}
      }
    }
  }' 
# Note: add --params '"conferenceDataVersion": 1' for Meet to be created
```

### Quick Add (Natural Language)
```bash
# Create event from a text string
gws calendar events quickAdd \
  --params '{"calendarId": "primary", "text": "Meeting with Alice tomorrow at 2pm for 1 hour"}'

gws calendar events quickAdd \
  --params '{"calendarId": "primary", "text": "Doctor appointment June 15 10am"}'
```

### Update Events
```bash
# Update event (patch — only send changed fields)
gws calendar events patch \
  --params '{"calendarId": "primary", "eventId": "EVENT_ID"}' \
  --json '{"summary": "Updated Title", "location": "New Location"}'

# Update event (full update — send all fields)
gws calendar events update \
  --params '{"calendarId": "primary", "eventId": "EVENT_ID"}' \
  --json '{
    "summary": "Updated Meeting",
    "start": {"dateTime": "2026-06-01T11:00:00+08:00"},
    "end": {"dateTime": "2026-06-01T12:00:00+08:00"}
  }'

# RSVP to an event (accept invite)
gws calendar events patch \
  --params '{"calendarId": "primary", "eventId": "EVENT_ID"}' \
  --json '{"attendees": [{"email": "me@example.com", "responseStatus": "accepted"}]}'
```

### Delete Events
```bash
# Delete an event (dry-run first!)
gws calendar events delete \
  --params '{"calendarId": "primary", "eventId": "EVENT_ID"}' \
  --dry-run

gws calendar events delete \
  --params '{"calendarId": "primary", "eventId": "EVENT_ID"}'
```

### Get Recurring Event Instances
```bash
# List all instances of a recurring event
gws calendar events instances \
  --params '{"calendarId": "primary", "eventId": "RECURRING_EVENT_ID"}'
```

### Move Event to Different Calendar
```bash
gws calendar events move \
  --params '{"calendarId": "source_calendar_id", "eventId": "EVENT_ID", "destination": "target_calendar_id"}'
```

---

## Calendar List (`gws calendar calendarList`)

```bash
# List all calendars the user has
gws calendar calendarList list

# Get calendar IDs and names
gws calendar calendarList list | jq -r '.items[] | "\(.id)\t\(.summary)"'

# Get primary calendar
gws calendar calendarList list | jq '.items[] | select(.primary == true)'

# Get a specific calendar's settings
gws calendar calendarList get --params '{"calendarId": "CALENDAR_ID"}'

# Add a calendar to list (subscribe)
gws calendar calendarList insert \
  --json '{"id": "CALENDAR_ID@group.calendar.google.com"}'

# Remove from calendar list (unsubscribe)
gws calendar calendarList delete --params '{"calendarId": "CALENDAR_ID"}'
```

---

## Calendars (`gws calendar calendars`)

```bash
# Get calendar details
gws calendar calendars get --params '{"calendarId": "primary"}'

# Create a new calendar
gws calendar calendars insert \
  --json '{"summary": "Project X", "timeZone": "Asia/Taipei"}'

# Update calendar name
gws calendar calendars update \
  --params '{"calendarId": "CALENDAR_ID"}' \
  --json '{"summary": "Updated Calendar Name"}'

# Delete a calendar (permanent!)
gws calendar calendars delete \
  --params '{"calendarId": "CALENDAR_ID"}' \
  --dry-run
```

---

## Free/Busy (`gws calendar freebusy`)

```bash
# Check when people are free/busy
gws calendar freebusy query \
  --json '{
    "timeMin": "2026-06-01T09:00:00Z",
    "timeMax": "2026-06-01T17:00:00Z",
    "timeZone": "Asia/Taipei",
    "items": [
      {"id": "alice@example.com"},
      {"id": "bob@example.com"},
      {"id": "primary"}
    ]
  }'

# Extract busy times for a user
gws calendar freebusy query \
  --json '{
    "timeMin": "2026-06-01T09:00:00Z",
    "timeMax": "2026-06-01T17:00:00Z",
    "items": [{"id": "alice@example.com"}]
  }' \
  | jq '.calendars."alice@example.com".busy'
```

---

## ACL (Access Control)

```bash
# List calendar ACL (who has access)
gws calendar acl list --params '{"calendarId": "CALENDAR_ID"}'

# Share calendar with a user
gws calendar acl insert \
  --params '{"calendarId": "CALENDAR_ID"}' \
  --json '{"role": "reader", "scope": {"type": "user", "value": "alice@example.com"}}'

# Give someone write access
gws calendar acl insert \
  --params '{"calendarId": "CALENDAR_ID"}' \
  --json '{"role": "writer", "scope": {"type": "user", "value": "bob@example.com"}}'

# Make calendar public
gws calendar acl insert \
  --params '{"calendarId": "CALENDAR_ID"}' \
  --json '{"role": "reader", "scope": {"type": "default"}}'

# Remove access
gws calendar acl delete \
  --params '{"calendarId": "CALENDAR_ID", "ruleId": "RULE_ID"}'
```

---

## Common Recipes

### Find Next Free Slot
```bash
# Check free/busy for next 8 hours and find gaps
gws calendar freebusy query \
  --json "{
    \"timeMin\": \"$(date -u +%Y-%m-%dT%H:%M:%SZ)\",
    \"timeMax\": \"$(date -u -v+8H +%Y-%m-%dT%H:%M:%SZ)\",
    \"items\": [{\"id\": \"primary\"}]
  }" \
  | jq '.calendars.primary.busy'
```

### Export Events to CSV
```bash
gws calendar events list --params '{
  "calendarId": "primary",
  "timeMin": "2026-06-01T00:00:00Z",
  "timeMax": "2026-06-30T23:59:59Z",
  "singleEvents": true,
  "orderBy": "startTime"
}' | jq -r '.items[] | [.summary, (.start.dateTime // .start.date), (.end.dateTime // .end.date), (.location // "")] | @csv' > events.csv
```

### Block Focus Time
```bash
# Create a 2-hour focus block
gws calendar +insert \
  --summary '🎯 Focus Time' \
  --start '2026-06-02T10:00:00+08:00' \
  --end '2026-06-02T12:00:00+08:00' \
  --description 'Deep work — no meetings'
```

### List Events with Attendees
```bash
gws calendar events list \
  --params '{"calendarId": "primary", "timeMin": "2026-06-01T00:00:00Z", "singleEvents": true}' \
  | jq '.items[] | {summary, attendees: [.attendees[]?.email]}'
```

---

## RFC 3339 Time Formats

Always use RFC 3339 format with timezone offset:
```
2026-06-01T10:00:00+08:00   # Taipei (UTC+8)
2026-06-01T10:00:00-07:00   # PDT (UTC-7)
2026-06-01T10:00:00Z        # UTC
2026-06-01                  # All-day event date (no time)
```

Generate current time:
```bash
date -u +"%Y-%m-%dT%H:%M:%SZ"             # UTC now
date +"%Y-%m-%dT%H:%M:%S%z"               # Local time with offset
```

---

## Gotchas

- **`singleEvents: true`**: Required for recurring events to expand into individual occurrences with `orderBy: startTime`
- **`calendarId`**: Use `"primary"` for the user's main calendar; for others, use the calendar ID from `calendarList list`
- **All-day events**: Use `"date"` field (not `"dateTime"`): `{"date": "2026-06-01"}`
- **Timezone**: Always include `timeZone` in event start/end, or use UTC offset in the dateTime string
- **`quickAdd`**: Understands natural language but is English-only
- **Attendees RSVP**: You can only RSVP on behalf of the authenticated user
- **Recurring events**: Editing one instance uses `eventId` with `_YYYYMMDD` suffix; editing all uses the series `eventId`
- **Calendar ID for groups**: `calendar-name@group.calendar.google.com`
