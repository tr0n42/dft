Subject: the ion cannon (design proposal)

How real it is: "Real physics, never built" (docs/destructive-toybox.md, "How real each kind is", which lists the ion cannon in that grade).

What it is meant to do (quoted, not summarised):
> "work on the ion cannon. I want to see it as something that strikes the earth, burrows into it, and melts the sidewalls while also vaporizing a lot of material. I don't mind if we lose mass here, but I think it would be best to try to conserve as much as possible. I like the idea of melting and turning into glass, obsidian, and other stuff, changing the material itself on the sidewalls as it burrows into a planet. I also think that we should allow it to come in at different angles other than straight up and down. Why don't you implement that and run it through the Critic engine and see if you can get something serviceable for me to test out."
(Benjamin, 9 Dec 2026)
> "We only need VISUAL accuracy, not sim accuracy... this is about destruction and mass conservation and not necessarily about pinpoint accuracy." (Benjamin, 9 Dec 2026)
The toybox's row: docs/destructive-toybox.md, the "Ion cannon" row (search "Ion cannon").

Proposal: docs/critiques/2026-12-09-ion-design/proposal.md

Code: none yet. Related existing code: the kinetic strike's channel (src/units/kinetic.rs `kinetic_cut`, `kinetic_call`), melt and glass looks (src/units/sapper.rs MELT_K, MELT_COOL_S, Look::MELT, Look::GLASS), materials (data/materials.toml; src/world.rs `change_cell`, which only changes a cell into a material of the same density), the art style (docs/art-style.md), the spectacle lever (docs/spectacle-lever.md).

Evidence: none (design stage). The game is a 2D cross-section of a planet: a slice, so the rock under the surface is drawn.

Scope: the whole proposal.
