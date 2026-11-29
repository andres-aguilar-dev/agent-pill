# How it works

Agent Pill polls three local sources every 1.5 s, maps what it finds to one list of sessions and redraws the pill only
when something changed. Nothing is written to the agents' folders and nothing leaves your Mac.

## Sources

| Source      | What it reads                                                                                                       | What shows up                                                                                          |
| ----------- | ------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| Claude Code | `~/.claude/sessions/<pid>.json`, one file per running `claude` process                                              | Every open session whose process is still alive, except the ones T3 Code started                       |
| T3 Code     | `~/.t3/userdata/statev2.sqlite`, opened read-only: threads, their latest run, pending requests and background tasks | Threads that are running or waiting for an answer, or that ended in the last 30 min and aren't settled |
| Cursor      | `~/Library/Application Support/Cursor/User/globalStorage/state.vscdb`, opened read-only: the agent chats' headers   | Chats (not archived) that are running or waiting for an approval, or that ended in the last 30 min     |

Claude Code sessions started by T3 Code (`entrypoint: "t3-code"`) are skipped because they already show up as T3
threads.

## Statuses

| Ring           | Status  | Claude Code    | T3 Code                                                               | Cursor                                                 |
| -------------- | ------- | -------------- | --------------------------------------------------------------------- | ------------------------------------------------------ |
| Blue, spinning | Working | `busy`         | latest run `running`, or work still running in the background (below) | the chat has an unfinished run                         |
| Amber, `?`     | Waiting | `waiting`      | a runtime request (question) not resolved yet                         | blocking pending actions (an approval)                 |
| Green, `✓`     | Done    | `idle`         | latest run `completed`                                                | `completed`                                            |
| Red, `!`       | Failed  | (not reported) | latest run `failed`, `interrupted` or `cancelled`                     | `aborted` (stopped) or `error`, or Cursor quit mid-run |

The time under a ring is how long the session has been running, or how long it took once it ended.

A T3 thread whose run ended but that still waits on background work keeps spinning: a subagent of its latest run, or
a pending background task that holds completion (an awaited command, a subagent or a background task). T3 lists
these threads under Working with a gray "Waiting" label; it means waiting on that work, not on you. Plain background
commands and monitors don't count, as in T3.

A Cursor chat's run spans from the message being sent to its last conversation checkpoint (or to the moment it was
stopped). Only the chat headers and one field of each chat (`status`) are read, inside SQLite: the conversation and
the encryption keys stored next to it never leave the database. Subagent chats belong to their parent and don't show
up on their own. A chat that was running when Cursor quit or crashed shows as failed instead of spinning forever.

## Clicking a ring

Hovering a ring highlights it, and clicking it brings the session's app to the front: T3 Code or Cursor for their threads and
chats, and for a Claude Code session the app that launched it (Terminal, iTerm, Ghostty, VS Code, Cursor…), found by climbing the
`claude` process's parents until one runs from inside an `.app`. It opens the app, not the session: neither app has a
link to a specific session. A session with no app above it (for example inside `tmux`) does nothing. Dragging still
works from a ring once the mouse moves a few pixels.

Right-clicking a ring opens a menu with **Dismiss**: the ring leaves the pill until that session starts a new run (it
ends, then works or waits again), so a session dismissed while working stays hidden when it finishes. Dismissals live
in memory only: restarting the app brings them back.

The pill never activates (so it never steals focus), and WebKit only tracks the mouse in an active window, so CSS
hover can't work on it. Instead the app checks where the mouse is every 40 ms and, while it's over the pill, tells the
page; no event tap and no extra permission. The window also accepts the first click, so one click is enough.

macOS also ignores cursor changes from an app that isn't active, so the pointing hand over a ring (or the `•••` button)
is set from Rust, after enabling the window server's `SetsCursorInBackground` property (private API).

## The window

- A borderless, transparent window at the status-bar level, on every Space and over full-screen apps
  (`FullScreenAuxiliary`), with no Dock icon and no minimize button.
- Drag it from anywhere. The `•••` button switches between vertical and horizontal.
- The window always matches the pill: it grows at once and shrinks after the animations end.
- The position is saved half a second after every move and restored on launch, unless that spot is on a display that
  is no longer connected.

## Sound when a session ends

When a session goes from working or waiting to done, the pill plays macOS's **Glass** sound; to failed, **Basso**.
Sessions that were already finished when the app started stay quiet, and several sessions ending at once play a
single sound. Turn it off or on from the menu bar icon (**Sound When a Session Ends**); turning it on plays it once.

## Opening at login

The first time the installed app runs (from `/Applications`), it adds a LaunchAgent at
`~/Library/LaunchAgents/Agent Pill.plist`. Turn it off or on from the menu bar icon (**Open at Login**); after the
first launch the app never turns it back on by itself. Dev builds never register.

Only one copy runs at a time (a file lock), so the LaunchAgent and macOS reopening the apps of the last session
don't end up showing two pills. Dev builds have their own lock and run next to the installed app.

## Permissions and privacy

None of macOS's privacy permissions are needed: no Full Disk Access, Accessibility, Automation or Screen Recording.
`~/.claude`, `~/.t3` and Cursor's `~/Library/Application Support/Cursor` are ordinary folders in your home, and the LaunchAgent doesn't need Automation access (an
AppleScript login item would).

The app makes no network requests. It reads only the files listed above, and never the `*.key` files next to the
Claude session files.

## Limitations

- Every source is an internal format with no public contract. An update of Claude Code, T3 Code or Cursor can change
  them;
  when a source can't be read, its sessions just disappear from the pill instead of crashing it.
- There's no real progress percentage anywhere, so a working ring spins instead of filling up.
- Claude Code only reports `waiting` in some cases. A permission prompt may still show as working.
- In T3 Code, a question that was never answered keeps its thread amber until it's resolved.
- Cursor: only the agent chats of the desktop app (not the `cursor-agent` CLI or cloud agents). The approval state was
  read from Cursor's code, not yet seen live: a chat waiting for an approval may show as working.
- macOS only. The app isn't signed with an Apple Developer ID (see [Building](building.md#installing)).
