---
name: hackmd-cli
description: CLI tool for managing HackMD notes and team notes. Use to create, view/export, update, and delete notes.
---

# HackMD CLI Skill

A skill for using the `hackmd-cli` tool to interact with HackMD notes and team workspaces.

## Critical Rules

> [!CAUTION]
> **NEVER** use HTTP client/fetching tools (such as `read_url_content`) or browser-based tools to retrieve or read the contents of a HackMD note.
> You **MUST** always retrieve note contents using the CLI export command:
> ```bash
> hackmd-cli export --noteId=<noteId>
> ```

> [!IMPORTANT]
> **Note Updates Replace Entire Content and Do Not Support Piping**:
> - `notes update` and `team-notes update` replace the **entire** content of the note. They do not perform partial edits or appends.
> - Unlike `create` subcommands, the `update` subcommands **do not** support reading content from stdin/piping. The `--content` option must be used.
> - To edit a note, always export it first, modify the text, and write the full content back using `--content`.

## Core Concepts

- **Binary Path**: The CLI is available as `hackmd-cli` (resolved via pnpm).
- **Authentication**:
  - The CLI reads the access token from the environment variable: `HMD_API_ACCESS_TOKEN`.
  - Alternatively, the access token is stored in `~/.hackmd/config.json` as:
    ```json
    {
      "accessToken": "YOUR_ACCESS_TOKEN"
    }
    ```
  - Custom HackMD endpoints can be specified via `HMD_API_ENDPOINT_URL` or as `hackmdAPIEndpointURL` in the config JSON.
- **Note IDs**: Most commands (export, update, delete) refer to notes via their unique ID (e.g., `WNkLM6gkS0Cg2cQ8rv7bYA`). This ID can be obtained from listing notes or creating a note.

---

## Workflow Patterns

### 1. Authentication & User Status

- **Verify Login Status**:
  ```bash
  hackmd-cli whoami
  ```
- **Login Interactive Prompt**:
  ```bash
  hackmd-cli login
  ```
  *(Note: Avoid running interactive login programmatically if you do not have direct stdin access. Prefer setting `HMD_API_ACCESS_TOKEN`)*

### 2. Managing Personal Notes

- **List Personal Notes**:
  ```bash
  hackmd-cli notes
  ```
  - Use `--output json` or `--output yaml` to get machine-readable output:
    ```bash
    hackmd-cli notes --output json
    ```
  - Sort or filter notes:
    ```bash
    hackmd-cli notes --filter="title=CLI" --sort="-createdAt"
    ```
- **Create a Personal Note**:
  - Direct content:
    ```bash
    hackmd-cli notes create --title="My New Note" --content="# Welcome to my note"
    ```
  - Piping content:
    ```bash
    cat document.md | hackmd-cli notes create --title="Imported Note"
    ```
  - Set permissions (options: `owner`, `signed_in`, `guest` / comments: `disabled`, `forbidden`, `owners`, `signed_in_users`, `everyone`):
    ```bash
    hackmd-cli notes create --title="Private Note" --content="Secret content" --readPermission=owner --writePermission=owner --commentPermission=disabled
    ```
- **Export/Read a Note**:
  ```bash
  hackmd-cli export --noteId=<noteId>
  ```
- **Update a Note**:
  - Updates replace the **entire** content of the note (partial updates are not supported).
  - The command **does not** support piping/stdin; the `--content` flag must be used.
  ```bash
  hackmd-cli notes update --noteId=<noteId> --content="# Updated content"
  ```
- **Delete a Note**:
  ```bash
  hackmd-cli notes delete --noteId=<noteId>
  ```

### 3. Managing Team Notes

> [!IMPORTANT]
> To interact with team notes, you MUST use the plural subcommand `team-notes` (running `team-note` will fail). Every command under `team-notes` also requires a valid `--teamPath=<teamPath>`.

- **List Teams**:
  Find your team paths using:
  ```bash
  hackmd-cli teams
  ```
- **List Team Notes**:
  ```bash
  hackmd-cli team-notes --teamPath=<teamPath>
  ```
  - Filter, sort, and machine-readable output arguments work similarly to personal notes:
    ```bash
    hackmd-cli team-notes --teamPath=<teamPath> --output json
    ```
- **Create a Team Note**:
  - Direct content:
    ```bash
    hackmd-cli team-notes create --teamPath=<teamPath> --title="Team Specs" --content="# Technical Design"
    ```
  - Piping content:
    ```bash
    cat spec.md | hackmd-cli team-notes create --teamPath=<teamPath> --title="Design Specs"
    ```
- **Update a Team Note**:
  - Updates replace the **entire** content of the note (partial updates are not supported).
  - The command **does not** support piping/stdin; the `--content` flag must be used.
  ```bash
  hackmd-cli team-notes update --teamPath=<teamPath> --noteId=<noteId> --content="# Updated team content"
  ```
- **Delete a Team Note**:
  ```bash
  hackmd-cli team-notes delete --teamPath=<teamPath> --noteId=<noteId>
  ```

---

## Troubleshooting

- **Command Not Found**: Ensure `hackmd-cli` is invoked. If command path issues occur, use the direct binary path `/Users/nathan/Library/pnpm/hackmd-cli`.
- **Authentication Error / Empty Responses**: Check if the token is correctly configured in `~/.hackmd/config.json` or verify that the `HMD_API_ACCESS_TOKEN` environment variable is exported correctly.
- **Subcommand team-note Not Found**: Ensure you are using `team-notes` (plural).
