# Game flow and the three kinds of upgrade

Benjamin, 15 Dec 2026 (his words; nothing here is built yet beyond the
levers and refits, which the run tree will drive):

> First and foremost, this game is an idler. You're watching things happen
> most of the time and you're making active decisions on upgrade PRIORITY,
> not the individuals themselves. The upgrade tree will be a center node
> with a dynamic number of branches eminating from it in a circle. The
> in-run upgrade tree is determined by the meta tree. That is to say that
> the upgrade tree only contains a certain number of upgrades and the rest
> are hidden. For example, our first run will be on a tiny asteroid where
> we only have basic upgrade options for the Cutter Branch, the Hauler
> Branch, and the Swarm Branch. So the tech tree would be generated with
> three main branches and all the upgrades behind them, with only the next
> upgrade's details visible, leading to the next. For example, the
> Hauler's initial upgrade set is Thrusters and Hauling Capacity. Each one
> of these will be leaves off of the main hauler node and the selection we
> make is not for the individual upgrade, but for the tree of upgrades,
> unlocked sequentially. So in this first round I'd only have three
> options: Hauler, Swarm, and Cutter. Each upgrade requires a material
> investment and an energy investment. Once an unlock occurs, units are
> upgraded and the next upgrade in the line occurs. All trees are
> researched at the same time but our priority choices (the number of
> which will be upgradable via the meta), will get the lion's share. So
> for example, choosing Cutter will allocate 50 percent of research energy
> and resources to the Cutter branch and 25 percent to Swarm and Hauler.
> As we unlock more unit types via the meta tree, which is more linear,
> the priority choices matter more. Once we finish or leave orbit from a
> body, we return to the main swarm, a mass of machines similar to our
> mother swarms on planets. The resources we gathered are returned to the
> main swarm and we get to allocate resources, including planet cores and
> special materials, to a meta tree. That meta tree is the
> feature-unlocker and special effects hub. It does things like unlocks
> the Sapper and then the nuclear sapper, etc. Its job is to enhance the
> functionality of the swarm while the in-run upgrade tree is reset every
> time and are largely numerical upgrades like capacity and unit caps and
> in-run optimization. Finally, I will be implementing a lottery system
> for permanent stat bonus and rare special upgrades. We will be using the
> lottery system to allow us to permanently upgrade our swarm right off
> the bat and to unlock exotic tech that can change the course of the
> game. That'll all come later, but this will help you classify the three
> upgrade types: Run-based, Meta-based, and Passive-Permanent-Special.

## The three kinds

| Kind | When | What it does | Example |
|---|---|---|---|
| **Run** | during a run, reset after it | numbers: capacity, unit caps, in-run optimisation; raises levers (data/levers.toml) | hauler hold, thruster speed, thruster agility |
| **Meta** | between runs, at the main swarm, paid with what the run brought back (planet cores, special materials) | unlocks features and units, decides which run upgrades a run's tree holds, raises how many priority picks there are | the Sapper, then the nuclear sapper |
| **Passive-Permanent-Special** | the lottery (later) | permanent stat bonuses from the start of a run; rare exotic tech | - |

## How the run tree works

- A centre node, with a branch per unit kind the meta tree has unlocked
  (first asteroid: Cutter, Hauler, Swarm), round it in a circle.
- Each branch is a sequence of upgrades. Only the next one's details show.
  The hauler branch starts with thrusters and hauling capacity.
- Every branch is researched at once, each upgrade paid in mass and energy.
  The player picks priorities, not upgrades: with one pick of three
  branches, the pick gets 50% of research mass and energy and the others
  25% each. The number of picks grows through the meta tree.
- Cost is the only gate (Benjamin, 23 Dec): every upgrade for a unit is there, most hidden until
  the one before is revealed, and no level is capped. A high level can cost more than a whole
  body is worth and so never finish on it. A branch whose next upgrade costs more than the
  body has left goes out of reach for the rest of the round; its priority share flows to the
  others (docs/design/meta-tree.md, question 13).
- When an upgrade completes, the units get it (haulers are refitted in place
  by couriers, docs/design/unit-pipeline.md §4) and the branch moves on.

## What this means for the code (not built yet)

- Each lever and upgrade gets a kind (run, meta, permanent).
- The swarm's buying today (`bot_buy`, one upgrade at a time, costs rising
  8× a level) becomes research: each branch fills with mass and energy at
  its priority share, and completes its next upgrade when full.
- A run tree is generated from the meta state: which branches, which
  upgrades in each, in what order.
