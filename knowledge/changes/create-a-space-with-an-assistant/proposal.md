# Create a space, on your own or with an onboarding task for AI

## Why

The owner rejected the custom build page: the plan and its approval should happen in the normal task flow. Create a space stays the onboarding wrapper. With **Start with AI**, the new space is created first and gets a real task — **Set up this space** — with the person's words and their files. The person taps **Hand over** on that task; the assistant writes a plan first; the person approves the plan in the normal plan page; the assistant then builds the space. 90% is the ordinary task flow; the 10% onboarding is making the space first, putting the files in it and writing the task page.

## What Changes

- **Create a space, with AI off by default.** The page takes a name, folders and files of every kind, and an optional **Start with AI**. Without AI the space is made and files are copied in as before (Markdown as pages, other files as file pages).
- **Start with AI creates the space first.** The form names the new space's assistant (**admin**, the built-in one) and asks what the space should be for. **Create space and task** makes the new space without showing a key, keeps the files in a hidden `space-builds/<id>` folder of that space, and makes a real task page **Set up this space** in it: plan first, not yet handed over, for admin, with the files as inputs. The new space opens on that task page.
- **The task is handed over normally.** The person reads or edits the page and presses **Hand over** (the ordinary task button). Because the task starts plan first, handing it over asks admin for a plan; the plan is read, changed and approved on the ordinary task and plan pages. The app no longer runs a build page, parses a plan, or makes the space's pages itself.
- **After the plan is approved the assistant builds the space.** The plan's steps become ordinary tasks in the new space; the assistant writes the pages and files there, including a home page and a page about what the space is for, and leaves out what the plan left out. The source folders are only read.
- **The onboarding task is for admin.** A brand-new space has only its built-in admin; choosing another assistant for a new space is not part of this pass.
- **Routes, docs and tests follow.** The old build page, brief and plan execution are removed; `space-builds/` stays hidden from lists; docs, changelog, decision, tests and the `create-a-space-with-an-assistant` change describe the onboarding task.

## Capabilities

### New Capabilities

- `create-a-space`: the Create a space page and entries, plain creation from files of every kind, and starting with AI through a real onboarding task that is handed over and planned in the normal task flow.

### Modified Capabilities

None. Bring in notes and the task/plan flow keep their promises.

## Impact

- **Where:** `web/app/create-space` holds the form, the scan, the plain copy and `prepareOnboarding`; Home, Settings, Bring in notes and the space menu lead there; `crates/server` keeps `/create-space` and the hidden `space-builds/` area. The old clean-space page, build page, brief and plan-reading code are gone.
- **No new contract, store action or server action.** It uses `POST /v1/spaces`, `PUT /v1/files/{sha}`, `POST /v1/team/push`, `POST /v1/do/job.begin`, `POST /v1/do/task.change`, and then the ordinary task hand-over, plan and step machinery.
- **Not in this change:** choosing another assistant for a brand-new space; the app executing plans; a hosted model; sync; moving or deleting source folders; a model run in the test suite.
