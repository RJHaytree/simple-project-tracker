# Projects domain design (v1)

Status: approved scope, not yet built · 2026-12-06

The Projects domain adds shared projects with tasks to the tracker's JSON API, delivered in six
phases on top of the finished identity layer. It follows the conventions in `AGENTS.md`: domains
under `src/domain/`, sub-domains when a domain grows past one concern, one action per file,
application code under `src/http/api/` mirroring the domain, and every route under `/api/v1`.

## Decisions

| Decision | Choice |
| --- | --- |
| Ownership | A user owns a project and invites members |
| Invitations | By email, including people without an account; the invite waits until they register with that address |
| Roles | Owner manages the project and its members; members handle tasks; non-members get 404 |
| Task status | Fixed: To do, In progress, Done |
| Status changes | All moves allowed; entering Done sets `completed_at`, leaving Done clears it |
| Task fields | Title, description, assignee, due date, priority, manual ordering |
| Extras in v1 | Labels, checklist items, comments, attachments |
| Removal | Projects are archived and can be restored; tasks are deleted |
| Verified email | Required for every project endpoint (`RequireVerifiedEmail`) |
| Activity history | Included in v1, recorded from Phase 3 |
| Responses | Laravel API Resource shape: `{"data": …}`, plus `links` and `meta` on paginated lists. Auth responses keep their OAuth-style token shape |
| JSON casing | snake_case |

## Domains and models

Three domains: `projects`, `tasks` (split into sub-domains, like `identity`) and `activity`. Each
exports only its public surface from its `mod.rs`.

| Domain | Models | Actions |
| --- | --- | --- |
| `projects` | `Project`, `ProjectMember` (owner or member), `Invitation` | create, update, archive, restore, delete, invite, accept_invitation, decline_invitation, remove_member, leave |
| `tasks::tasks` | `Task`, with `TaskStatus` and `Priority` enums | create, update, move, assign, delete |
| `tasks::checklists` | `ChecklistItem` | add, update, remove |
| `tasks::labels` | `Label`, joined to tasks through `task_label` | create, update, delete, sync |
| `tasks::comments` | `Comment` | add, edit, delete |
| `tasks::attachments` | `Attachment` | upload, delete |
| `activity` | `Activity` | none called directly; listeners record domain events |

`projects` may later split into sub-domains (for example `projects::members`) if it grows the way
`identity` did.

- **Task fields:** title, description, status, priority (Low, Medium, High, Urgent), assignee (a
  project member, optional), due date (optional), position within its status, `completed_at`.
- **Invitations** store the invited email, the inviting user, a single-use token and an expiry.
  Invite emails link to `{FRONTEND_URL}/invitations/{token}` (the same app-link pattern as password
  resets). An invite for an email without an account stays pending and appears in that user's
  invitations once they register with it.
- **Attachments** are stored on the local disk in development and on S3 later (the framework's `s3`
  feature), with a 10 MB limit per file and an allowed list of file types. Downloads use a
  short-lived signed URL.

## Status, ordering and activity

A task can move between any two statuses; the status rules exist for their side effects, not to
block moves.

- **Status** is a Rust enum, so the compiler checks every status is handled wherever it matters.
- **Entering Done** sets `completed_at`; **leaving Done** clears it.
- **Ordering:** each task has a position within its status column. `move` changes status and
  position together in one transaction, so a column never has gaps or duplicates.
- **Activity:** actions emit domain events (`TaskCreated`, `TaskStatusChanged`, `TaskAssigned`,
  `CommentAdded`, `MemberJoined`, `ProjectArchived` and similar). A listener in `activity` writes
  one row per event: project, task (if any), actor, kind, the changed fields and the time. The
  other domains never depend on `activity`.

## API conventions

- Every route sits under `/api/v1`, signed in (`Authorization: Bearer …`) with a verified email.
- Single resources and lists are wrapped in `{"data": …}`; paginated lists add `links` and `meta`.
- Field names are snake_case; resources are explicit structs, never serialized models.
- Routes follow Laravel resource conventions with shallow nesting: a task is created under its
  project, then addressed as `/tasks/{task}`.
- Errors: 401 signed out, 403 email not verified, 404 not found or not a member, 409 changing an
  archived project, 422 validation (`{message, errors}`), 429 rate limited.

## Endpoints

| Area | Method and path | Who |
| --- | --- | --- |
| Projects | `GET /projects` (`?archived=true` for archived) | Members |
| | `POST /projects` | Any verified user |
| | `GET /projects/{project}` | Members |
| | `PATCH /projects/{project}` | Owner |
| | `DELETE /projects/{project}` | Owner |
| | `POST /projects/{project}/archive` · `DELETE /projects/{project}/archive` (restore) | Owner |
| Members | `GET /projects/{project}/members` | Members |
| | `DELETE /projects/{project}/members/{user}` | Owner removes anyone; a member removes themself (leave) |
| Invitations | `GET /projects/{project}/invitations` · `POST /projects/{project}/invitations` | Owner |
| | `DELETE /projects/{project}/invitations/{invitation}` (cancel) | Owner |
| | `GET /invitations` (mine) | The invitee |
| | `POST /invitations/{invitation}/accept` · `DELETE /invitations/{invitation}` (decline) | The invitee |
| Tasks | `GET /projects/{project}/tasks` (filter by status, assignee, priority, label, overdue; sortable; paginated) | Members |
| | `POST /projects/{project}/tasks` | Members |
| | `GET /tasks/{task}` · `PATCH /tasks/{task}` · `DELETE /tasks/{task}` | Members |
| | `PUT /tasks/{task}/position` `{status, position}` | Members |
| Checklist | `POST /tasks/{task}/checklist-items` · `PATCH /checklist-items/{item}` · `DELETE /checklist-items/{item}` | Members |
| Labels | `GET /projects/{project}/labels` · `POST /projects/{project}/labels` | Members |
| | `PATCH /labels/{label}` · `DELETE /labels/{label}`; set on a task via `PATCH /tasks/{task}` `{label_ids}` | Members |
| Comments | `GET /tasks/{task}/comments` · `POST /tasks/{task}/comments` | Members |
| | `PATCH /comments/{comment}` | Author |
| | `DELETE /comments/{comment}` | Author or owner |
| Attachments | `GET /tasks/{task}/attachments` · `POST /tasks/{task}/attachments` (multipart) | Members |
| | `GET /attachments/{attachment}/download` (short-lived signed link) | Members |
| | `DELETE /attachments/{attachment}` | Uploader or owner |
| Activity | `GET /projects/{project}/activity` · `GET /tasks/{task}/activity` (paginated) | Members |

## Permissions

| Action | Owner | Member | Non-member |
| --- | --- | --- | --- |
| View project, tasks, comments, activity | Yes | Yes | 404 |
| Edit, archive, restore or delete the project | Yes | No (403) | 404 |
| Invite, cancel invites, remove members | Yes | No (403) | 404 |
| Leave the project | No (owner must delete or, later, transfer) | Yes | 404 |
| Create, edit, move, assign or delete tasks | Yes | Yes | 404 |
| Manage labels and checklist items | Yes | Yes | 404 |
| Edit a comment | Own only | Own only | 404 |
| Delete a comment or attachment | Any | Own only | 404 |

Archived projects are read-only: any change returns 409 until the project is restored. Policies sit
in each model's file and hide other users' records with `Access::deny_as_not_found()`.

## Phases

Each phase ships on its own with feature tests and a green CI run.

1. **Projects core:** `Project`, ownership, CRUD, archive and restore, `ProjectPolicy`, verified
   email required, `{"data": …}` resources and pagination.
   - [x] Scaffolded: tables, `Project` + `ProjectMember`, `create` action, `ProjectPolicy` (`view`,
     `manage`), `GET /projects`, `POST /projects`, `GET /projects/{project}`, verified email,
     `Data<T>` wrapper, 7 tests
   - [ ] Remaining: `PATCH`/`DELETE`, archive and restore (409 on archived), `?archived=true`,
     pagination `links`/`meta`, `role` as an enum
2. **Members and invitations:** invite by email (accounts or not), accept, decline, cancel, remove,
   leave; invite email with an app link.
3. **Tasks and activity:** task fields, status side effects, ordering and `move`, assignee checks,
   filters and pagination; domain events and the `activity` listener from the first task.
4. **Labels, checklists and comments.**
5. **Attachments:** uploads, size and type limits, signed downloads, local disk then S3.
6. **Activity endpoints and polish:** project and task history endpoints, API review.

## Later (v2 candidates)

- Transfer project ownership.
- Notifications (email or push) for assignments and mentions.
- Custom statuses per project, if the fixed set proves limiting.
