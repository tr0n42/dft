## Game-flow critic: building the meta tree (currencies, prices, build order, pacing)

**Leverage:** rich. Two currencies, conversion, the pulse and the survey all meet here. The measured economy already makes body kinds pay different currencies, and the proposal hasn't used that yet.

**Theme:** On theme. Samples are trophies taken from eaten cores, and elements are the matter consumed. Prices in named elements send the swarm hunting for the world that holds them, which is the detection path Benjamin set (meta-tree.md:126-137). One gap: nothing at home shows what was eaten, because a purchase disappears into one number, `built_kg` (master.rs:330).

### Levers found
1. **Sample yield** (meta MATTER > CORE SAMPLES, meta-tree.toml:1319; lottery +x%). The proposal's formula is kt x rung. Levers: a multiplier per rung, and purity counting toward samples (Deep survey already reads purity). On screen, the vault's core grows a ring per tier.
2. **Conversion rate and efficiency** (meta MATTER). Rate is tonnes an hour; efficiency is the share kept, with slag as the loss. On screen, refinery stacks at home that smoke less as efficiency rises. Tiers: 50/70/85/95%.
3. **What the pulse and the launch burn** (meta VOYAGE, beside Pulse lens). Today `take_share` takes a proportional slice of everything held (master.rs:346, 526, 556). With named prices this becomes a choice: burn O first, then Si, never anything a price names.
4. **The spin's price ramp** (meta KNOWLEDGE). How fast it rises and its floor, so MUTATION REROLL has something to bend.
5. **What a card shows** (meta VOYAGE). `hide_top = 5` (campaign.toml:116, targets.rs:304) hides the commonest elements. Those are Fe and Si, which stage 1's prices ask for.
6. **Early-launch penalty and CORE SALVAGE share** (meta VOYAGE). Tiers: 25/50/75% of the core, never a Heart.

### Wouldn't it be cool if...
- **In-run:** *Assay* (Hauler or Swarm branch). Haulers sort ore into named elements before the pulse, so the haul comes home already converted. Cargo glows by element. It eases the conversion bottleneck at home: a run pick that competes with a meta node. *Appetite*: a priority setting that steers cutters toward cells holding the element the Forge wants, at +10/20/30% of their time.
- **Meta:**
  - *Shopping list*: pin a node, the cards rank elements by its price, and a card is marked "finishes SAPPER".
  - *Home digests while you hunt*: the hold converts over the next run's game time. Rate then means something, and the Home page has a refinery to watch.
  - *First of its kind*: a first-capture bonus per core kind (+1 sample on every later core of that kind), so the CORES tab pays the way a Pokédex does.
  - *Transmutation* (stage 4, paid in Hearts): bulk elements turned into a scarce one at a poor rate. Gold came from 2 bodies in 24 runs, so a bad run of Surveys could otherwise block a node for good.
- **Lottery:**
  - +x%: +10% samples from Nickel cores, or +5% conversion efficiency.
  - New behaviour: *Marrow*, the core's inclusion (troilite, pyrite: cores.toml) also pays samples. Or *Lode sense*, every card shows one lode element.
  - Game changer: *Philosopher's maw*, the hold's oxygen (32% of everything gathered, economy-summary.txt) converts into whatever the cheapest unaffordable price lacks. Or *Hoard interest*, the vault's unspent cores (`CoreHeld`, never spent as mass) yield samples every run, a compounding hoard.

### Hooks missing now
1. [major] **Samples are linear in core mass.** The proposal's kt x rung gives 7-56 samples on these bodies, by my count from economy-runs.csv. Earth's core is about 2e18 kt, so this currency is meaningless by stage 5. A "whole sample" step on the lottery price (Q11) also loses its meaning. Elements are meant to climb kt, Mt, Tt (Benjamin); samples should stay at a human scale. Proposal: samples = rung weight x (1 + log2(core kt / ref)), or a root of the mass. AdVenture Capitalist pays 150·sqrt(lifetime/1e15) and Cookie Clicker a cube root (Pecorella, [The Math of Idle Games, Part III](https://www.gamedeveloper.com/design/the-math-of-idle-games-part-iii)). Fix it before a script prices 166 nodes against it.
2. [major] **There is no element stock to spend.** `Master::elements` is everything ever gathered, counted before the pulse and never reduced (master.rs:321-323, 492). The hold is kept by material, and launches and purchases take a proportional share of it (master.rs:526, 556). So Ni saved for the SAPPER is burnt in every pulse, 8-14% a trip by campaign.toml:35-38 over 3-100 LY, and some leaves with every starter load. What to add: a per-element stock, plus a draw order for pulses and launches as data (lever 3).
3. [major] **Conversion has no clock.** Between runs the book has only the stardate (`days`), and the trip on screen is a fixed 8 s (campaign.toml:13). If conversion is instant, CONVERSION RATE does nothing. Choose a time base now: the next run's game time, or the trip's days. The trip's days would also give warp coils their first cost, a lever upgrade-ideas.md:101 calls "empty".
4. [minor, but it changes the most play] **Cards hide the elements on stage-1 prices.** Rank card elements by what the Forge wants, not by rarity.
5. [minor] **Prices are set node by node, not by stage.** There are 11 stage-1 meta nodes plus 29 levels of the five built Forge items (campaign.toml:56-103), each priced at 1-2 runs. Add up, that collides with "sapper after 4-5 runs". Budget each stage's income, then split it across that stage's nodes.
6. [minor] **The means hide the bimodality.** Fe is 1310 kt a run on metal-rich bodies against 102 on comets, and Ni is 146 against 1 kt on stony shards (economy-elements.csv). SAPPER's 200 kt Ni is 1.4 runs on metal-rich bodies and about 200 on stony ones. Price against "runs on the right kind of body" and show that on the card. Gathered income also overstates what reaches the hold, before the pulse and the starter load are taken out.
7. [minor] **The economy tool only takes `--brood`** (economy.rs:55). Pricing stage N needs runs with stage N's owned nodes, which means a meta-loadout input.
8. [minor] **Built mass is one float** (master.rs:330). Record what each node built, and of which elements, so the home city can draw each unlock as a structure.

### Combos and trade-offs
- The data already gives the run-to-run trade-off. Comets pay samples and exotics: cores of 12-22 kt, Co 40 kt, U and Pt, but Fe of only 102 kt. Metal-rich bodies pay Fe and Ni in bulk. Stony shards pay Si, Al and Ca, and Ag from one lode, with no Ni. A price of samples + Fe + Ni makes the player alternate body kinds, so runs differ.
- One sample currency for both the lottery and the Forge makes every spin a gamble against a sure unlock. That is good tension, provided the spin's ramp and node prices are tuned together.
- Once elements are named, Pulse lens becomes stronger than it is today. A draw-order node would compete with it for the same job.
- Early launch with CORE SALVAGE is the natural answer to a body whose run branches have all gone OUT OF REACH. Show it there.
- Brood's +0.12 strength a level and the game-speed nodes shorten runs. Set the "4 hours to the sapper" target in real hours at the speeds the player has bought, not at 1x.

### Confidence
Medium-high on the hooks, which rest on the code and the 24 measured runs. Low on the exact tier numbers, which are my own suggestions.

Files: C:\users\tron\Downloads\DFT\src\master.rs, C:\users\tron\Downloads\DFT\src\targets.rs, C:\users\tron\Downloads\DFT\data\campaign.toml, C:\users\tron\Downloads\DFT\data\cores.toml, C:\users\tron\Downloads\DFT\src\bin\economy.rs, C:\users\tron\Downloads\DFT\docs\critiques\2026-12-23-meta-build\economy-elements.csv

Sources: [The Math of Idle Games, Part III (Game Developer)](https://www.gamedeveloper.com/design/the-math-of-idle-games-part-iii)
