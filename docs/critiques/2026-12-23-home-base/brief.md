Subject: the home base between runs, and the game loop around it (design proposal)

How real it is: fiction. A game menu and a meta loop for a drone swarm that eats planets; the
pulse to light speed and the warp factor are fiction; the stardate, light-years and the time
travel takes are numbers the screen shows.

What it is meant to do (quoted, not summarised): Benjamin's words of 23 Dec 2026, word for word,
at the top of docs/critiques/2026-12-23-home-base/proposal.md; his earlier words on the meta game
(15 Dec) in docs/design/upgrade-flow.md:1-41.

Proposal: docs/critiques/2026-12-23-home-base/proposal.md

Code: none yet. What exists that it builds on:
- the run's end: src/units/exit.rs, src/units/prize.rs, src/master.rs, game/src/runtree.rs;
- the tutorial run: data/bodies/tutorial-0-1km.toml, data/scenarios/tutorial-0.toml,
  docs/design/tutorial-0.md;
- the upgrade tree page whose look the menus follow: game/src/treepage.rs, game/src/blockfont.rs,
  data/blockfont.txt;
- the galaxy sky: game/src/galaxy.rs;
- the stockpile window ("the Material menu is a lot like what we already have"):
  game/src/stockpile.rs.

Evidence: no pictures yet (design stage). The tree page's look can be read from
game/src/treepage.rs.

Scope: everything in the proposal: the pulse, the 8 s trip and stardate, the megacity home
screen and its five buildings, the statistics list, the materials page, the meta and lottery
placeholders with four working early upgrades, target selection (three bodies, thumbnail,
distance, time estimate and its accuracy, element list and its accuracy and length, grade), and
the loop from the tutorial onward.
