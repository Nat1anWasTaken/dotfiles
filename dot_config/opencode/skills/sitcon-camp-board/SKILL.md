---
name: sitcon-camp-board
description: Manage SITCON Camp 2026 issue board ("卡片") using glab CLI, targeting https://gitlab.com/sitcon-tw/camp-2026/board.
---

# SITCON Camp 2026 Board Management Skill

Use the `glab` CLI to manage issues (referred to as "卡片") on the SITCON Camp 2026 issue board.

## Repository Context

- **Target Repository**: `https://gitlab.com/sitcon-tw/camp-2026/board` (or shorthand `-R sitcon-tw/camp-2026/board`).
- **Default CLI Context**: Always specify `-R sitcon-tw/camp-2026/board` when executing commands to ensure operations target the correct project board regardless of the current working directory.

## Core Concepts & Terminology Mapping

- **卡片 (Card)**: Maps directly to a **GitLab Issue** in the target repository.
- **新增 / 建立 卡片**: Create a new issue.
- **更新 / 修改 卡片**: Update an issue.
- **刪除 / 移出 卡片**: Delete or close an issue.
- **「[組別名稱] 的 board」** (e.g., *課活組的 board*): Maps to querying/listing issues with the specific label **`組別::[組別名稱]`** (e.g., `組別::課活組`).

## Mandatory Label Rules

Every issue/card in this project must adhere to the following labeling constraints:

1. **組別 (Group) Label**: Must have at least one label representing the responsible team, matching the pattern `組別::<組別名稱>`.
2. **Status Label**: Must have exactly one status label (not the GitLab issue state field, but the label itself) matching the pattern `Status::<狀態名稱>`.

### Valid Group (組別) Labels
- `組別::總召組`
- `組別::行政組`
- `組別::庶務組`
- `組別::課活組`
- `組別::編輯組`
- `組別::紀錄組`
- `組別::隊輔組`
- `組別::開發組`
- `組別::財務組`
- `組別::設計組`
- `組別::行銷組`

### Valid Status Labels
- `Status::Inbox`: Initial state for cross-group collaboration requests, waiting to be acknowledged/accepted.
- `Status::To Do`: Task accepted but not started yet.
- `Status::Doing`: Task currently in progress.
- `Status::Review`: Task completed and ready for review/closure.
- `Status::Waiting`: Task blocked (e.g., waiting for vendors, venue coordination, or other external blockers).

---

## Workflow Patterns

### 1. Listing & Querying Cards ("卡片")

- **List All Open Cards**:
  ```bash
  glab issue list -R sitcon-tw/camp-2026/board
  ```

- **Query a Specific Group's Board** (e.g., `課活組的 board`):
  Filter issues using the `組別` label:
  ```bash
  glab issue list -R sitcon-tw/camp-2026/board --label "組別::課活組"
  ```

- **Filter by Group and Status**:
  ```bash
  glab issue list -R sitcon-tw/camp-2026/board --label "組別::開發組,Status::Doing"
  ```

- **Search Card by Title / Keywords**:
  ```bash
  glab issue list -R sitcon-tw/camp-2026/board --search "宿舍"
  ```

### 2. Creating Cards ("卡片")

> [!IMPORTANT]
> When creating a card, you must provide at least one `組別` label and a `Status` label (usually `Status::Inbox` or `Status::To Do`).

- **Create a Card**:
  ```bash
  glab issue create -R sitcon-tw/camp-2026/board --title "[開發] 部署專案至測試環境" --description "需設定 CI/CD 並部署至 Staging 伺服器。" --label "組別::開發組,Status::Inbox" --yes
  ```

### 3. Updating Cards ("卡片")

- **Modify Title or Description**:
  ```bash
  glab issue update <issue-id> -R sitcon-tw/camp-2026/board --title "新標題" --description "新描述"
  ```

- **Move Card Status (Update Status Label)**:
  To transition a card, add the new `Status` label and remove (unlabel) the old one:
  ```bash
  glab issue update <issue-id> -R sitcon-tw/camp-2026/board --label "Status::Doing" --unlabel "Status::To Do"
  ```

- **Add/Remove Group Responsibility**:
  ```bash
  glab issue update <issue-id> -R sitcon-tw/camp-2026/board --label "組別::設計組" --unlabel "組別::行銷組"
  ```

### 4. Close or Delete Cards ("卡片")

- **Close a Card (Standard Resolution)**:
  This marks the card as closed without deleting the history. Often paired with changing status to `Status::Review` or removing the `Status` label if completed.
  ```bash
  glab issue close <issue-id> -R sitcon-tw/camp-2026/board
  ```

- **Delete a Card (Hard Removal)**:
  Use only when a card was created by mistake.
  ```bash
  glab issue delete <issue-id> -R sitcon-tw/camp-2026/board
  ```

### 5. Viewing Card Details

- **View Card in CLI**:
  ```bash
  glab issue view <issue-id> -R sitcon-tw/camp-2026/board
  ```

- **Open Card in Browser**:
  ```bash
  glab issue view <issue-id> -R sitcon-tw/camp-2026/board --web
  ```

- **Comment on a Card**:
  ```bash
  glab issue note <issue-id> -R sitcon-tw/camp-2026/board -m "已經跟廠商聯繫，預計下週一回覆。"
  ```

---

## Troubleshooting

- **Authentication Errors**: Run `glab auth status` to check connection and credentials.
- **Repository Permission**: Ensure the user has Developer access (or higher) on `sitcon-tw/camp-2026/board` to create/edit issues and labels.
- **Label Mismatches**: Use `glab label list -R sitcon-tw/camp-2026/board` to fetch the exact spelling of project-specific scoped labels.
