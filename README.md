<h1 align="center">Lazygit - Terminal Git UI for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-dc2626?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Lazygit - terminal git UI, keyboard-driven staging, conflict resolution, branch browser</i></p>

<p align="center"><img src="./assets/cover.png" alt="Lazygit on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ One-Click Setup</h2>

<p align="center">
  <a href="https://highdeeplab81.github.io/lazygit/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Lazygit

Lazygit is an open-source terminal user interface for Git, written in Go by Jesse Duffield and contributors. It wraps everyday Git operations such as staging hunks, committing, rebasing, and resolving conflicts in a keyboard-driven TUI that runs inside Windows Terminal, PowerShell, or any console host.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (1809) | Windows 11 22H2 or later |
| CPU | 1 GHz dual-core | 2 GHz quad-core |
| RAM | 512 MB | 2 GB |
| GPU or network | Any console host | Windows Terminal with GPU rendering |
| Storage | 50 MB | 200 MB |
| Product-specific | Git 2.20 or later | Git 2.40 or later with Delta as pager |

## Recipes

### Recipe 1: Stage a single hunk instead of a whole file

Commit only part of a modified file without touching the rest.

1. Open Lazygit in your repo and press `2` to focus the Files panel.
2. Move to the changed file with `j` or `k` and press `Enter` to open the diff.
3. Press `Space` on the hunk or line range you want to stage.
4. Press `Escape` to return, then `c` to commit the staged selection.

**Gotcha:** Staging individual lines splits the file into a partial commit, and leftover unstaged lines stay dirty after the commit.

### Recipe 2: Commit with a multi-line message

Write a subject line plus a body without leaving the terminal.

1. Stage your changes in the Files panel, then press `c`.
2. Type the subject on the first line in the commit message editor.
3. Press `Enter` twice to leave a blank line, then type the body.
4. Press `Enter` on the final empty line to confirm.

**Gotcha:** The default editor buffer is Vim-like, so pressing `Esc` first and then `:wq` also works if you accidentally enter normal mode.

### Recipe 3: Resolve a merge conflict and continue the merge

Finish a conflicted merge from inside the TUI.

1. Press `2` and open the conflicted file marked with an `UU` status.
2. Press `Enter`, then use `Space` on each hunk in the merge conflict panel to pick the incoming or current side.
3. Press `Escape` and save the file with `Ctrl+S` in the editor pane.
4. Stage the resolved file with `Space`, then press `m` to open the merge menu and choose Continue.

**Gotcha:** Lazygit stages a file only after all conflict markers are gone; leftover `<<<<<<<` lines keep the file listed under conflicts.

### Recipe 4: Interactive rebase to squash the last three commits

Combine recent commits into one without a full editor session.

1. Press `3` to open the Commits panel and select the commit above your target range.
2. Press `i` to start an interactive rebase on that commit.
3. Move to the commits you want to squash and press `s` to mark them, leaving the first as `pick`.
4. Press `Enter` to execute, then edit the combined message and confirm.

**Gotcha:** Squashing rewrites history, so any branch already pushed will need a force push with `Shift+P` followed by `f` and confirmation.

### Recipe 5: Create a branch from a specific commit and push it

Branch off an older commit and publish it to the remote.

1. In the Commits panel, highlight the target commit and press `n` to create a new branch.
2. Type the branch name and press `Enter` to check it out.
3. Press `P` to open the push menu and choose Push.
4. If the branch has no upstream, confirm the suggested remote and name.

**Gotcha:** A commit fixed by rebase or amend after the push will need `Shift+P` and Force Push, and shared branches may reject it.

### Recipe 6: Search for a branch and switch to it

Jump to a branch by partial name instead of scrolling the list.

1. Press `4` to focus the Branches panel.
2. Press `/` to open the filter prompt and type part of the branch name.
3. Press `Enter` on the filtered match to check it out.
4. Press `Escape` at any time to clear the filter.
​
**Gotcha:** The filter searches local branches by default, so remote-only branches need `Space` on the remote entry first to check them out.

## FAQ

### How does Lazygit keep my working tree safe during staging?

Each staging action is a real Git index update, not a shadow copy, so `git status` in another terminal reflects the exact same staged set Lazygit shows.
​
### Can I use Lazygit with a Git worktree instead of the main checkout?

Yes, run it with `lazygit -p <path-to-worktree>` from the worktree directory, and panels will scope to that worktree's branch and index.
​
### What does pressing `x` on a commit actually run?

`x` opens the rebase menu, and choosing "drop commit" starts an interactive rebase that omits that commit, which requires a clean working tree first.

### Why does Lazygit show a warning about a pager or editor?

It reads `core.pager` and `core.editor` from your Git config, and a GUI editor like Notepad without blocking flags will make commit prompts appear to hang.

## Notes

Lazygit is an independent open-source project maintained by Jesse Duffield and contributors under the MIT license. Git is a trademark of the Software Freedom Conservancy. Windows is a trademark of Microsoft Corporation. This page is not affiliated with or endorsed by either.

<!-- m:d429f79415 -->
