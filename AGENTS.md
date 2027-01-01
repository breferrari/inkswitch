# inkswitch

**inkswitch** lets one e-ink reader hold more than one firmware and choose between them when it starts, without a changed build of any of them. The first target is the Xteink X4 Pro (ESP32-S3, 16 MB flash). The first feature is being built, and it works on the maintainer's reader. Principles: [`.specify/memory/constitution.md`](.specify/memory/constitution.md).

## Required reading

Read these before specifying, planning, or implementing:

- [`.specify/memory/constitution.md`](.specify/memory/constitution.md), the binding principles
- [`README.md`](README.md), what the project is and where it stands
- the research it starts from, in the inkslate repository: [dual boot on the X4 Pro](https://github.com/breferrari/inkslate/blob/main/docs/research/2026-12-27-x4pro-dual-boot.md) and its [follow-up](https://github.com/breferrari/inkslate/blob/main/docs/research/2026-12-27-x4pro-dual-boot-followup.md)
- the spec, the plan, and the contracts of the feature your task refers to, under `specs/`

## Who decides

- **The maintainer** is [@breferrari](https://github.com/breferrari). They decide scope, releases and the constitution, approve specs and plans, and merge. Offer ideas, don't schedule them.
- **You** are whoever is contributing, or the agent working for them. An agent asks the person it works for before it starts a task or publishes in their name. Running `/next-task` is that asking: the claim is pushed first, so others see it, and nothing is built before the yes to the plan. Only the maintainer's own yes counts as the maintainer's.

## Every fact has one home

Tasks live only in `backlog/`: no `tasks.md`, no roadmap that holds the state of a task, no task status in the README. A change in behaviour edits the spec of that feature in the same pull request. GitHub issues are for people [without write access](#how-work-moves); each becomes a task that links back.

**No work without a task.** What somebody asks for becomes a task in `backlog/` before it is started, with acceptance criteria, and nobody has to ask for the task. There are three exceptions: a small fix of a bug that was just reported, a small fix of wording, and a small fix from a fork. There the pull request is the record. The board is where people see what is going on, so work without a task cannot be seen.

**A small fix** is a fix of a bug or of wording that changes nothing a spec describes. It needs no spec and no `plan.md`. It has a task, with a short plan and the yes to it, unless it fixes a bug that was just reported, or only wording, or comes from a fork: then make a branch from `origin/main`, fix it, and open the pull request, without `/next-task`. Whoever merges it creates no task for it.

**What a status says.** A task is In Progress while somebody builds it. It goes to To verify in the pull request that brings the last of what can be built, when the next move is the maintainer's: every open criterion is something they can try right now, or the writing down of what that try showed, and the task says what to try. Whoever records the result ticks those and sets it Done. If the try showed a fault, the note says what failed, and the task goes back to To Do without its assignee. It is Done when every criterion is met. For taking work, a dependency counts as met when it is Done or in To verify on `origin/main`. A task with the label `waits` waits for something else than a task. Its description starts with `Waits for`, and nobody takes it unless somebody names it.

**How a task reaches `main`.** With the pull request of its own work. A task made for later goes on the branch of the work at hand. Only when there is no such work does it get a pull request with nothing but tasks, on a branch named `tasks-` and a few words. A branch `isw-N` always means that somebody has that task.

**Several at once.** Agents work side by side, each in its own worktree and branch, and none has to know what the others do.

- The tool gives the next free id, and sees every worktree of this clone and every pushed branch. Push what you created before you build on it. Two agents can get [the same id](.claude/skills/next-task/SKILL.md#the-same-id-twice) only in separate clones that both have not pushed.
- Only the branch that holds a task edits it. A task is held while it is In Progress, by its assignee. In To verify nobody holds it. If two branches did edit one, the second keeps both changes, but only one of each line in the header.

**A task is kept true as part of the work.** It moves to In Progress in the commit that starts it. Each criterion is ticked in the commit that meets it. The pull request that finishes the task sets its end state before it is merged, and is not ready while a task it touches says something else than the work.

**Questions, decisions and features** are in the backlog too, and the steps put them there:

- [A question](.claude/skills/next-task/SKILL.md#a-question-comes-up) that holds up work is on the task it blocks, or on the feature's "Shape ..." task. The spec keeps its text, and the backlog holds what is open.
- [A decision](.claude/skills/next-task/SKILL.md#a-decision-is-made) names the spec or task it came from. One that replaces another leaves the old one in place.
- [A feature is a milestone](.claude/skills/speckit-tasks/SKILL.md#milestones), named like its directory in `specs/`. The name on its tasks is the whole milestone: do not run `tools/backlog milestone add`.
- What a feature's tasks have in common is [one document](.claude/skills/speckit-tasks/SKILL.md#the-plan-of-tasks), "Plan of tasks: NNN-name". It is written once and holds no state.
- Research for a feature's plan is that feature's `research.md`. Research that belongs to no feature yet is a note in `docs/research/`, named by its date and its subject. It gives a source for each claim, and says what it could not verify. It has a task, like other work. A note states facts and decides nothing: what is decided from it is a decision.

**The mock of the web page is binding.** The page is built to match [the mock](specs/002-web-installer/mock/README.md) that the maintainer settled. Anything added, left out, reworded or moved needs a yes before it is built, from the maintainer or from whoever they name for it. A pull request that changes the page shows its screens beside those of the mock.

## How work moves

1. **Shape:** `/speckit-specify`, then `/speckit-clarify` if something is open, then `/speckit-plan`. The maintainer approves the spec, then the plan. After the plan, wait for that approval. What is open goes on the feature's "Shape ..." task, and what the plan decides goes to `backlog/decisions/`.
2. **Split:** `/speckit-tasks` turns the plan into tasks in the backlog, after the maintainer's yes to the list. Then `/speckit-analyze` reports what does not fit, before the first one is taken. Each finding the maintainer accepts becomes a task. The spec, the plan and the tasks reach `main` in the pull request of the "Shape ..." task, before any task that builds is taken.
3. **Build:** `/speckit-implement` goes through all the tasks of a feature, phase by phase. `/next-task` takes the one next ready task to a pull request. One task is one pull request. The only exception is a test that fails until another task is built: it shares that task's pull request, so `main` stays working.
4. **Merge:** the maintainer merges. An agent never merges without their yes for that pull request.
5. **Clean up:** whoever merges runs `tools/clean-up` right after it. It removes the worktree and local branch of each merged pull request. First stop what you left running in one. Uncommitted changes and work without a merged pull request stay: what it leaves for you to decide, never force. If it leaves a folder for its build output alone, add that output to the list in the tool. `/next-task` starts with it too, for what others merged. `--dry-run` only shows.
6. **Look back:** when each of a feature's tasks is Done, or in To verify, or has the label `waits`, `/speckit-converge` compares the code with the spec. What is missing becomes new tasks after the maintainer's yes.

A small fix skips steps 1 and 2. `/speckit-checklist` is optional. It runs after the plan and before `/speckit-tasks`. `/speckit-constitution` establishes or amends the principles.

**With write access,** the task is the entry: create it, and open no issue. **Without write access,** open an issue for anything larger than a small fix. It becomes a task that links back. Then work from a fork, and open a draft pull request when you take a task, so others see it is taken.

The steps are Spec Kit's own, changed where they read or write what belongs in the backlog. So are single lines of the plan and checklist templates. The changed tasks template is in `.specify/templates/overrides`. Installing or updating Spec Kit may put the stock steps back: compare them with ours, take what is new, and keep the backlog in them.

Run the steps where the maintainer can answer. The full cycle in `.specify/workflows` cannot run through in one go here: `/speckit-implement` stops until the pull request of the "Shape ..." task is merged. Run it again after the merge.

**Commit messages, and the titles and texts of pull requests and issues, are imperative.** No prose.

- Title or subject: one short command that names the change, such as "Fix the order of writes in remove". Not "Say that ..." and not a sentence about the change.
- Text: a short list, each line a command. Then what was checked, what was not, and the task. A commit needs a text only when the subject does not say enough.

The skills are in `.claude/skills`, and `.agents/skills` is a link to it.

## Commands

```sh
tools/backlog task list --ready --plain      # tasks with no open dependency; /next-task says what can be taken
tools/backlog task view isw-N --plain   # one task in full
tools/backlog board                          # the board; `tools/backlog browser` opens it as a page
git submodule update --init                  # once in each clone and worktree, before the menu app is built
tools/clean-up --dry-run                     # which merged worktrees and branches would go
node tools/clean-up.test.mjs                 # after a change to tools/clean-up
```

Use `tools/backlog` to change tasks, not an editor. It runs a pinned Backlog.md through `npx`, so it needs Node and installs nothing. Spec Kit needs no install either: its skills and scripts are in the repository. `tools/backlog instructions` explains it.

## Checks

Before a commit that changes code, the checks of what it touched must pass. CI runs all of them but those with an emulator. In a pull request it leaves out a check that reads none of the changed files: `tools/ci-skips` has the lists. When a check starts to read a new place, change its list. On `main` it runs everything.

```sh
make -C common test                                    # common/: the shared C code, on a computer; and after a change to bootloader/ or menu/: no reader or firmware is named there (principle V). It needs a git clone
(cd installer && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace)
(cd installer && cargo clippy --workspace --all-targets --all-features -- -D warnings && cargo test -p inkswitch --all-features)   # with the commands that the default build does not offer
(cd installer && RECORD=1 cargo test -p inkswitch --all-features --test calls)   # no check: it writes the record of the calls to esptool anew. Only when a change of the calls, or of the made firmwares, is meant. The pull request says which lines changed and why
(cd installer && cargo build -p inkswitch-core --target wasm32-unknown-unknown)   # the rules still build for a browser
idf.py -C bootloader bootloader && idf.py -C menu app  # needs ESP-IDF v5.5.5; CI builds both and checks their sizes
tests/emulator/run.py --qemu <file>                    # after a change to the loader, or to which images the installer calls whole; its head says what to build, and with which emulator
tests/emulator/keys.py --qemu <file>                   # after a change to the menu app; look at the pictures if they change
tests/emulator/install.py --qemu <file>                # after a change to the list of an install, or to the loader
tests/emulator/add.py --qemu <file>                    # after a change to the list of an addition, or to the loader
tests/emulator/setup.py --qemu <file>                  # after a change to the list for both slots, or to the loader; takes some minutes
tests/emulator/remove.py --qemu <file>                 # after a change to the list of a removal, or to the loader
tests/emulator/update.py --qemu <file>                 # after a change to the list of an update, or to the loader
tests/emulator/back.py --qemu <file>                   # after a change to what writes a slot from the card, or to the loader; its head says what else to build; takes some minutes
tests/emulator/put_back.py --qemu <file>               # after a change to what puts a firmware back from the menu, or to the loader; its head says what else to build; takes some minutes
tests/emulator/chip.py --qemu <file> --esptool <file>  # after a change to install, add, update, restore, remove, setup or to how esptool is started; takes some minutes
tests/emulator/released.py --qemu <file> --firmware <file>  # after a change to the loader or to when the menu opens; without the firmware it says "not run", which is no pass
node tools/clean-up.test.mjs                           # after a change to tools/clean-up
node --test tools/ci-skips.test.mjs                    # after a change to tools/ci-skips or to .github/workflows/ci.yml
(cd web && npm ci --ignore-scripts)                    # once in each worktree: the one package of the page
node web/build.mjs && node web/build.mjs --untried --to web/build-untried && node --test web/test/*.test.mjs   # after a change to web/ or installer/web. It takes the loader and the menu app that are built, if they are of this tree, and wasm-bindgen of the version it names. BROWSER names the browser: a Chromium, then a Firefox. web/serve.mjs serves the page. The second build can write to a reader, and is never public
node web/soon.mjs                                      # the page that says that the installer is coming, into web/build-soon. The workflow `publish` puts it online
python3 tests/emulator/built_test.py                   # after a change to how the emulator's scripts see an old build
python3 tests/emulator/emulator_test.py                # after a change to how they wait
# tests/browser/reader is a link to web/reader. On Windows git has to be told to make links
(cd tests/browser && npm ci --ignore-scripts && node --test guard_test.mjs gate_test.mjs)   # after a change to web/reader/guard.js or gate.js, or to tests/browser: what a page may send
node tests/browser/emulated_test.mjs --qemu <file>     # after a change to web/reader; takes some minutes
node tests/browser/emulated_page_test.mjs --qemu <file> --esptool <file>   # after a change to web/reader, web/page or installer/web; its head says what to build
node tests/browser/emulated_restore_test.mjs --qemu <file> --esptool <file>   # after a change to web/reader, to the restore in web/page, or to installer/web; its head says what to build; takes some minutes. ONLY=<words> as below
node tests/browser/emulated_setup_test.mjs --qemu <file> --esptool <file>   # after a change to web/reader, to the set-up in web/page, or to installer/web; its head says what to build; takes a quarter of an hour. ONLY=<words> as below
node tests/browser/emulated_write_test.mjs --qemu <file>   # after a change to its writer.js or gate.js, or to web/reader; takes some minutes. ONLY=<words> runs the cases with these words
# tests/browser/usb_port.py gives a real browser on Linux the emulated chip as a USB port; docs/proofs/p7-browser-read.md, p8-browser-write.md, p9-browser-backup.md and p12-browser-kept-backup.md say how it was used
```

The emulator's scripts refuse a build that is not from this tree as it is now, and print what they ran on. A proof that quotes a run quotes that line.

**The emulator answers first.** Try in it what it can show, before a real reader is asked for, also for a model that nobody here has. What only a reader can show goes in one list, in the task it belongs to, and holds up nothing else. Do not ask for a reader at each step.

**What was not seen on a reader is marked in one place.** The constitution asks for the mark. It is a field of the record that the claim belongs to, such as `on` and `proof` in `profiles/releases.toml`, or one line where there is no such field, and it is replaced when a reader shows it. No sentence repeats it elsewhere: not in the code, in another document or in a task, and on the page only where its spec asks for it. Such sentences stay behind when the fact changes. Say what was seen and how.

**Rules for code.**

- Keep the code modular, organized and clean. One file does one job, and says at its top or in its header which. Files that belong together are in a folder of their own, once there are enough of them to group. Decisions are apart from what touches the hardware, so they can be tested on a computer. A new reader model, panel or firmware is added in one place, without a change to the rest. Build for what is needed now, and leave room for more only where a spec or a task names it.
- `bootloader/` is the loader: it stays under 32 KB, and uses no display, no card and no network (principle VII). `menu/` is the menu app. `common/` is the C of both that decides and touches no hardware, with a test that runs on a computer.
- `installer/core` decides and never acts: no serial port, no file, no network, and it builds for `wasm32-unknown-unknown`. `installer/cli` holds the only code that talks to a reader. `installer/web` gives the rules to the page and adds none.
- `web/` is the page: plain files, no framework, and one package, esptool-js, fixed by its version and by the hash of each file taken from it. Only `web/reader/reader.js` has the port, and each command goes through `web/reader/guard.js`. Only `web/files` has folders and files of the owner's computer. No model and no firmware is named there. Each script is fixed by its hash, nothing is loaded from another place, and there is no service worker, because it would outlive a corrected page.
- A format that exists in C and in Rust, such as the record, is checked in both against the same test data.
- No reader model and no firmware is named outside `profiles/` and test data (principle V).
- Rust: no `unwrap`, `expect` or `panic!` outside tests, no `unsafe`, a doc comment on every public item. C: warnings are errors.
- Code taken from another project keeps its notice, and says where it came from.
- A comment says what the code cannot: an invariant, a format rule, a hardware fact. Not history and not decisions.

**Nothing is written to a reader without the yes of the person it belongs to,** and never before a full backup of its flash exists and was checked, unless that person skips the backup. That is principle III of the constitution, and it binds an agent as it binds a person.

Before the pull request, read the README and the documents against the change, and update anything it made stale.
