# gws People Sub-Skill

Covers contact management and profiles via `gws people`. Requires the `https://www.googleapis.com/auth/contacts` scope (or `contacts.readonly`).

---

## People and Contacts (`gws people people`)

### Get User Profile
```bash
# Get details of the authenticated user
# Note: personFields is required to specify what data to retrieve.
gws people people get \
  --params '{"resourceName": "people/me", "personFields": "names,emailAddresses,photos"}'
```

### Search Contacts and Directory
```bash
# Search contacts matching a query string
gws people people searchContacts \
  --params '{"query": "Alice", "readMask": "names,emailAddresses,phoneNumbers"}'

# Search domain directory (enterprise workspace profiles)
gws people people searchDirectoryPeople \
  --params '{"query": "Bob", "readMask": "names,emailAddresses", "sources": ["DIRECTORY_SOURCE_TYPE_DOMAIN_PROFILE"]}'
```

### List Directory People
```bash
# List all domain directory profiles (requires directory admin/access)
gws people people listDirectoryPeople \
  --params '{"readMask": "names,emailAddresses", "sources": ["DIRECTORY_SOURCE_TYPE_DOMAIN_PROFILE"]}'
```

### Create a Contact
```bash
gws people people createContact \
  --json '{
    "names": [
      {
        "givenName": "Jane",
        "familyName": "Doe"
      }
    ],
    "emailAddresses": [
      {
        "value": "jane.doe@example.com",
        "type": "work"
      }
    ],
    "phoneNumbers": [
      {
        "value": "+1-555-555-0199",
        "type": "mobile"
      }
    ]
  }'
```

### Update a Contact
Updating requires the contact's `resourceName` and an `updatePersonFields` mask indicating which fields to update.
```bash
# Update contact email
gws people people updateContact \
  --params '{"resourceName": "people/c1234567890", "updatePersonFields": "emailAddresses"}' \
  --json '{
    "etag": "ETAG_FROM_GET_RESPONSE",
    "emailAddresses": [
      {
        "value": "new.email@example.com",
        "type": "work"
      }
    ]
  }'
```

### Delete a Contact
```bash
gws people people deleteContact --params '{"resourceName": "people/c1234567890"}'
```

### Batch Operations
```bash
# Batch delete contacts
gws people people batchDeleteContacts \
  --json '{"resourceNames": ["people/c1", "people/c2"]}'
```

---

## Contact Groups (`gws people contactGroups`)

### List Groups
```bash
gws people contactGroups list
```

### Get a Group
```bash
gws people contactGroups get --params '{"resourceName": "contactGroups/GROUP_ID"}'
```

### Create a Group
```bash
gws people contactGroups create \
  --json '{"contactGroup": {"name": "Project Team"}}'
```

### Delete a Group
```bash
gws people contactGroups delete --params '{"resourceName": "contactGroups/GROUP_ID"}'
```

---

## Connections (`gws people connections`)

### List Connections (All Contacts)
```bash
# List all your contacts
gws people connections list \
  --params '{"resourceName": "people/me", "personFields": "names,emailAddresses"}'
```

---

## Common Recipes

### Find Contact Email Address by Name
```bash
gws people people searchContacts \
  --params '{"query": "Jane Doe", "readMask": "emailAddresses"}' \
  | jq -r '.results[].person.emailAddresses[].value'
```

### Bulk Import Contacts from JSON
```bash
# Process a JSON list of contacts and create them
jq -c '.[]' contacts.json | while read -r contact; do
  gws people people createContact --json "$contact" > /dev/null
done
```

---

## Gotchas

- **`personFields` / `readMask` / `updatePersonFields`**: These parameters are **mandatory** in almost all read and update requests. The API will return an error (usually 400 Bad Request) if they are missing. Common field strings: `names`, `emailAddresses`, `phoneNumbers`, `organizations`, `addresses`, `biographies`.
- **`etag`**: When updating a contact, the request body must contain the `etag` string that was returned in the most recent get/search response for that contact to verify no other updates occurred concurrently.
- **Resource Names**: Contact IDs are resource names in the format `people/c<number>` (for custom contacts) or `people/12345` (for profile pages).
