---
name: devlog-update
description: Add the latest work to the dev log site (devlog/) and HANDOFF.md, and republish the dev log artifact. Use at the end of a stretch of work (a round of fixes, a feature landing, a milestone closing), or when Benjamin asks to update the dev log.
---

# Dev log update

Benjamin wants the game's development told as it happens: a site of pages,
one per milestone, with screenshots, problems, solutions, research,
references, and where things are heading. The source is `devlog/` in the
repo, published as one multi-file artifact at
https://claude.ai/artifact/MdeFLZ2W8w6SGGDpuSsDwL.

## Layout

- `devlog/index.html`: the cover (commits-per-day chart, milestone cards).
- `devlog/0N-<name>.html`: a page per milestone, full HTML documents, sharing
  `log.css` (styles: Chakra Petch, IBM Plex Sans and Mono, the mockup's
  void/lamp colours) and `log.js` (the picture lightbox).
- `devlog/img/*.jpg`: pictures, named `m<N>-<what>.jpg`. Make them with
  `python tools/devlog_img.py <src.png> <name> [x0,y0,x1,y1] [max_width]`
  (JPEG quality 84, at most 1600 wide).
- The newest page is "In progress". Its "Live log" is `<ol class="tl"
  id="live">`: one `<li>` per stretch of work, `<span class="d">` the date
  and time of day, `<b>` the headline, then the details.
- Animated GIFs (Benjamin, 9 Dec): where motion is the point (a plume
  churning, a slide, a pulse, a switch-off), film one with
  `FPS=10 CROP=x0,y0,x1,y1 W=480 sh tools/film/gif.sh devlog/img/m<N>-<what>.gif <from_s> <to_s> <game args>`
  (5-8 s, under about 3 MB) and put it in a figure like a picture. Use
  them at the moments that matter, not for every entry.
- Figures: `<figure><img ...><figcaption><span class="k before">Found</span>`
  or `<span class="k">Fixed</span>` and a `<b>` title, then plain words.

## Steps

1. Read what changed: `git status`, `git diff --stat`, the session's
   findings. Note only what's true and checked: numbers measured, fixes
   seen working in a film or a test. Say "found, not fixed" when that's
   where it stands. No claims the sources don't support.
2. Add a `<li>` to the live log of the current page in plain words: what
   was wrong, why, what changed, what it looks like now, what's still open.
3. Add before-and-after pictures where a fix is visible (stack two frames
   with PIL, label them BEFORE / AFTER, then `tools/devlog_img.py`).
4. When a milestone is complete: set its page to done, add its "next" link,
   start the next page (copy the current page's frame), and add a card to
   index.html.
5. Update HANDOFF.md: the current work section (what's done, what's open,
   in work order) so a fresh session can carry on.
6. Republish: `get_artifact` on the slug for the live version, then
   `publish_files` with slug, base_version and every changed file (`as` the
   path under devlog/, e.g. `07-skeptical-pass.html`, `img/m7-rim-fix.jpg`;
   `path` the absolute path). Open the artifact for Benjamin afterwards.
7. Commit only when Benjamin asks.
