# Art direction

Benjamin, 16 Dec 2026: "make a director that the critic talks to for ideas
and communicates style choices. the director should be able to research and
find inspiration as needed. It'll also need to communicate with the
cinematic critic as well for ideas."

The art director (`.claude/agents/art-director.md`) is the creative lead
beside the critics: it researches, names the obvious version of a design,
proposes bolder directions and sets style choices. The art critic holds work
to those choices; the art and cinematic critics bring it their questions.
The agents can't message each other, so the author carries the messages,
word for word, and every message is kept here.

## Files

- `style-choices.md`: standing style choices that Benjamin approved. They
  hold for every unit, and the art critic holds work to them as firmly as
  to docs/art-style.md.
- `habits.md`: default looks to break, found by the director in the work.
  The director checks every subject against them.
- `<yyyy-mm-dd>-<subject>/`: one folder per subject:
  - `brief.md`: the brief the director was given (facts only);
  - `direction.md`: its direction, word for word (the obvious version,
    three directions, its recommendation, style choices, ideas for the
    cinematic critic);
  - `choice.md`: which direction Benjamin picked, in his words, and the
    style choices that stand for this subject;
  - `answers.md`: the director's answers to the critics' questions after a
    build, word for word.

## The round

1. **Direction** (design stage): the director gets a facts-only brief and
   hands back its direction. Saved to `direction.md`.
2. **Benjamin picks** a direction (or a blend). Written to `choice.md`;
   choices meant for every unit go to `style-choices.md`.
3. **Build**, then the **critics** (critic skill): the art critic and the
   cinematic critic read the subject's `direction.md` and `choice.md`. Each
   ends its review with "Questions for the director".
4. **The director answers**: it is given the reviews and answers their
   questions. Saved to `answers.md`; the author builds from them.
5. Repeat 3 and 4 until the critics pass it and Benjamin likes it.

Reference pictures the director downloads go in `out/art-refs/` (ignored by
git, never published); the direction cites each by URL.
