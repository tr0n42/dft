---
name: commit-rule
description: Commit every finished stretch of work without asking; push only after 4pm Eastern daily
metadata:
  type: feedback
---

From 8 Dec 2026 Benjamin wants everything committed as it's finished, without asking ("you already know all the commit serials and you can go back if you need to"). Push only when it's after 4pm Eastern (EST) that day.

**Why:** he'd rather not be asked each time; commits are easy to go back to.
**How to apply:** after each verified stretch of work, commit (with the Co-Authored-By line). Check Eastern time in PowerShell (`[TimeZoneInfo]::ConvertTimeBySystemTimeZoneId([DateTime]::UtcNow,'Eastern Standard Time')`); after 16:00, push too. Mention the commit hash in the report. Also in CLAUDE.md's Git section.

Never use `TZ=...` in Git Bash to tell the time: this machine has no time-zone data, so it silently reads GMT. On 11 Dec a bash wait loop with TZ=America/New_York finished at 3:15 pm Eastern and the day's commits were pushed before 4. Check with the PowerShell line right before every push, even after waiting.

It happened again on 23 Dec: a `TZ=America/New_York` wait loop pushed at 11:33 am Eastern. A background wait-and-push must be written in PowerShell, comparing `[TimeZoneInfo]::ConvertTimeBySystemTimeZoneId([DateTime]::UtcNow,'Eastern Standard Time').Hour` to 16. Never write it in bash.
