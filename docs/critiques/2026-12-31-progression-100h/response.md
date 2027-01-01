# Response to the game-flow critic (31 Dec 2026)

Hooks:

1. **Priority shares and paths aren't modelled (major): accepted.** `cands.truncate(paths)`
   followed by `cands[0]` made MORE PATHS and HIVE MIND's paths inert, and `research.min(0.9)`
   clipped HIVE MIND's x1.5. The model's research pool is now split among the `paths`
   best-weighted branches by weight, each buying from its own pool, as the game's research does
   (units/research.rs). A research share over 0.6 now makes research cheaper instead of drawing
   more of the energy. See the commit after this file.
2. **Bodies carry no richness, core kind or Hearts (major): deferred to Benjamin.** Hearts are
   his design (23 Dec: exotic one-tile centres of the richer worlds, for advanced research), and
   the game has none yet. Adding a richness and Heart chance per offer is the next model change
   once he says how Hearts should pay (docs/economy/progress.md, Next).
3. **The lottery is one scalar, and the base player spins (minor): accepted in part.** The
   curve's reference player is now the engaged player with no lottery (Benjamin, 30 Dec: nothing
   may depend on it); the lottery is reported as what it takes off that. Named prizes with the
   nodes' effect syntax are deferred to the game's lottery (it's a placeholder today).
4. **Capstones follow reach order, not choice (minor): deferred.** Opposed pairs (an `excludes`
   field) are a design question for Benjamin (he set "limited capstone points", not exclusions).
   The idea is in the ledger.
5. **Home time is a constant (minor): deferred.** It becomes a stat when ROVING or INSTINCTS is
   taken up.

Trade-offs:

- **TRANSMUTATION's price cut dominates: accepted.** It is now x0.8, was x0.6.
- **Specialisation only starts at stage 3: noted for Benjamin.** Before THE HERD, energy binds
  and every branch's nodes are today's game's. The design doc now says so.
- **The AI beats every player profile: noted.** The profiles are AI modules too. A human's edge is
  judgement the modules lack (reading a body's richness, once bodies have it). Keeping the AI
  myopic about bold picks is an option for Benjamin.
- **Casual (safe picks) finishes behind hands-off: noted for Benjamin.** Safe picks earn less per
  hour, since a run's income goes with the body's mass and its time with the square root of it.
  Whether caution should be punished this much is his call.
- The lever table's rows came from before the capstone changes: accepted; it is rerun whole.

Ideas (molts, ROVING, doctrines in opposed pairs, INSTINCTS, galaxy character, lottery's
Scent, Unbroken swarm, Memory of the dark) went into docs/design/upgrade-ideas.md as "idea".
