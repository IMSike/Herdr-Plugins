# ADR 0014 — Windows job objects per pane

- **Status**: accepted
- **Date**: 2026-11-28

## Context

The sidebar measures a pane by walking its shell's process tree, from parent to child. On Windows, a process whose parent ends is attached to nothing: its parent id names a process that no longer runs, and the walk no longer reaches it (Linux attaches it to `init`, with the same effect). Agents start such processes all the time: Claude Code runs each command through a `bash -c` that ends at once, so a command left in the background (`cmd &`, a dev server, a watcher, `tail -f`), and the console host it keeps, drop out of the pane, of its workspace and of Herdr's total. A process that starts and ends between two runs (5 seconds) also counts no CPU at all: builds and tests, made of many short processes, were underestimated.

Herdr runs panes in no job. Options studied:

| Option | Pros | Cons |
|---|---|---|
| a. Remember which pane each process was in, in `sample.json` | No system change | Misses a parent that starts and ends between two runs: Claude Code's `bash -c`, the main case; nothing for short processes' CPU |
| b. Ask Herdr for a job (Windows) or a cgroup (Linux) per pane | Right for every plugin | Waits for Herdr |
| c. The plugin puts each pane in a job object | Orphans stay in the job (the system keeps them there); the job counts the CPU of ended processes; one system call to read it | Changes running processes: joining a job cannot be undone; Windows only |
| d. Watch process creation (ETW, WMI) | Sees every process | A long-running process, which a plugin must not have; administrator rights for the kernel's events |

## Decision

Option c, on Windows, off by default (`jobs = true` in `sidebar.toml`, which the menu's settings change): for a command's first seconds, a program that requires leaving its job fails to start a process (see the two jobs), with an error that does not tell why. That is rare, and no tool measured meets it, but it is a failure the plugin would cause in someone else's program: the setting's help in the menu warns of it.

- **Two jobs per pane**: an outer one, which lets no process leave it, and an inner one, nested in it, which lets them (`JOB_OBJECT_LIMIT_BREAKAWAY_OK`). The shell is put in both. Claude Code starts its commands outside its job (`CREATE_BREAKAWAY_FROM_JOB`): with one job letting them leave, they left it and were not counted; with one job not letting them, their start would fail. With two, such a process leaves the inner job and stays in the outer one: it starts, and it is counted. Each run puts it back in the inner job: in the outer one only, a process it starts outside its job in turn would fail to start. Until then (the next run, about 5 seconds), a program that requires it fails; Claude Code started by Claude Code, with no run in between, works. Measured in a throwaway Herdr session, with a real Claude Code.
- **No limit**: no CPU or memory quota, no `KILL_ON_JOB_CLOSE`. Closing a pane does what it did; its orphans keep running, as before.
- **When**: at `pane.created` (`herdr-sidebar enroll`), so that the shell is in its jobs as soon as possible, and at each run (`tick`) that has not used up its 4 seconds, for a pane still without jobs. `enroll` only gives the jobs, and `show` changes nothing: only `tick` saves what the jobs counted.
- **Only the shell is put in them**: what it starts from then on joins them by inheritance. The processes already running in the pane's tree stay out, counted through the tree as before: one may keep a job of its own for its children (`claude.exe` does, as any Node), and, put in the pane's jobs, it could no longer put its new children in its own (measured with Node). A process is put back in the inner job only if it is still in the outer one once opened. No process is put in a job before the shell: empty, a job nests in the job of the first process put in it, whose limits then apply to the pane's (a Node's job ends its processes with it).
- **Panes left out**: a pane whose shell is already in a job (Herdr started by a program that puts its processes in one) gets no jobs: nested in that job, they would change what it does to the pane's processes (the outer job keeps them from leaving it). Neither does a pane whose shell is an MSYS2 or Cygwin program (Git Bash), told by its runtime (`msys-2.0.dll`, `cygwin1.dll`) next to it or in `..\usr\bin` (Git's `bin\bash.exe` starts `usr\bin\bash.exe`): that runtime starts its processes outside its job when the job allows it (measured), so each command would run in the outer job only, where a program that requires leaving its job fails, until the next run.
- **Holding the jobs**: a job's name disappears with its last handle, even while processes run in it. The plugin copies each job's handle into the pane's shell (`DuplicateHandle`, read-only, not inherited): the jobs, and their names, last as long as the shell. The names follow the shell: `Local\herdr-sidebar-<pid>-<start>`, `-i` for the inner job.
- **Measuring**: a pane's processes are its tree and its jobs' members, once each: their memory and their shells. Its CPU is what its jobs counted since the previous run (saved in `sample.json`), plus, from their own CPU times as before, the processes not in a job the previous run read. Herdr's total adds the jobs' members to its server's tree likewise.
- A third exception to "no `unsafe`" ([CONTRIBUTING](../../../CONTRIBUTING.md#code-conventions)): no safe crate creates a named job, nests jobs or copies a handle into another process.

## Consequences

- A pane's figures include its orphans (background commands, dev servers, their console hosts) and the CPU of processes that ended between two runs.
- Measured cost (272 processes): reading a job's counts and members, 4 µs; the run's reading of every process (13 to 16 ms) stays.
- Running processes are in jobs until they end; `jobs = false` gives no job to new panes, those that have one keep it until they close, and each run still puts back in their inner job the processes that left it: without that, these could not start a process outside their job until they end. A program can tell it runs in a job (`IsProcessInJob`); since Windows 8, jobs nest, so a program can still create its own.
- A process that, in the outer job only, puts its children in a job of its own can no longer be put back in the inner one: Node does so at its first child process. It then fails if it requires leaving its job itself, until it ends; measured, Node never does, detached processes included, and its children, in its job, can still leave theirs.
- Not covered: processes started elevated (the plugin cannot put them in a job), through the Explorer or a service (they do not inherit the job), the processes already running when the pane got its jobs (those of the panes open when `jobs = true` is turned on), with what they start, the panes left out (see above), and the orphans of a closed pane, whose jobs end with its shell.
- Linux is unchanged: a pane's figures stay those of its tree.
