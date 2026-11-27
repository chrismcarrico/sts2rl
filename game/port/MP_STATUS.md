# Co-op multiplayer: status

The simulator plays co-op parties of 2 to 4 players (`Sim::new_coop_run`, `Sim::sandbox_coop`),
one agent per player (`acting_players`, `legal_actions_for`, `step_as`; Python `Sts2Sim(...,
characters=[...])` and `sts2rl.ma_env.Sts2MultiAgentEnv`). The model and the rules are described
in `game/README.md` (*Co-op*) and `port/MP_BRIEF.md`.

## How it is checked

- **Single player unchanged**: `crates/sts2/tests/sp_digest.rs` replays 120 fixed runs (every
  character; random, greedy and high-HP play; ~69k steps) and compares a per-step digest of the
  legal actions, the event log and the observable state with a recording made before the
  multiplayer work. The 2000-run fuzz gives the same statistics as before (764,329 steps, 139 wins).
- **Content**: `cargo xtask mp-audit` — every C# multiplayer marker in a content file's header
  (owner filters, player counts, per-player loops, multiplayer scaling, shared events, local-player
  checks; 490 in all) is acknowledged in the Rust code (`// MP:`, `// MP-OK:`, `// MP-APPROX:`), and
  no single-player placeholder (`PlayerId::SOLO`, `player_creature()`, ...) is left: 0 / 0.
- **Co-op behaviour**: two-player tests in `crates/sts2/tests/mp_*.rs` (every multiplayer-only card
  and power, owner filters of every kind, scaling overrides, turn flow, death, rooms, votes,
  events); the invariants check ownership of every card, relic, potion, orb and pet.
- **Co-op robustness**: `fuzz -- N 0 --players 2..4` — random acting player, invariants, replay
  verification, clone/save shadows; high-HP parties play complete runs.
- There is no recorded co-op behaviour of the original to compare with.

## Approximations (`MP-APPROX` in the code)

The original's code for these is not in the decompiled headers kept with the port.

| Where | What the port does |
|---|---|
| Synchronizers (rewards, shop, rest site) | Screens run one player after another in slot order; the original shows them at once. Outcomes are the same unless one player's choice changes what another is offered (shared bags, shop restocks). |
| Treasure | One relic per player from the shared bag, rolled in slot order; each player takes or leaves their own. |
| Map | Each living player votes; most votes wins, a tie goes to the lowest slot. |
| Events | A shared event (`IsShared`) runs once, driven by the first living player; any other event runs once per living player with their own instance; an event that starts a fight ends the room for the players after its owner. |
| Dead players outside combat | A player who died outside combat (an event's HP cost) takes no part in events, shops, rest sites, treasure or map votes until the party wins its next fight, which revives them at 1 HP. The run is lost only when every player is dead. |
| Dead players in combat | A dead player stays among the combat's creatures (as in single player until the fight ends): enemy moves that hit every player can still apply powers to them (`Creature.CanReceivePowers`'s body is not preserved; the port checks only that the creature is in combat and hittable). Their hand and energy stay as they were; they cannot act, and every power is cleared when the fight is won. |
| Trial (Reject → Double Down) | In single player the run is abandoned, as in C#; in co-op the chooser dies (the option `ThatWillKillPlayerIf(true)`) and the party goes on. |
| End of turn | The end-of-turn phases run once every living player is ready, for all players together; no backing out of a ready turn. |
| Extra turns | Any player asking for one gives one to every player; turn numbers are shared. |
| Combat setup / relic bags | Players are set up (deck shuffled, relic bag filled) in slot order from the shared streams. |
| Listener order | Across players, player-major (each player's models in slot order). |
| Enemy HP | `combat::scale_hp_for_multiplayer`: `hp × players`, for every enemy at spawn and where the C# calls `ScaleHpForMultiplayer` (encounter and act ignored). |
| Power scaling | Base `GetScaledAmountForMultiplayer`: `amount × players` for powers marked `ShouldScaleInMultiplayer`; overrides (Artifact, Buffer, Plating, Skittish, Slippery) use their own formulas; applied to powers that enemies receive. |
| Map generation | The single-player map (the `isMultiplayer` branch of the generator is not preserved). |
| Decimillipede segments | Their HP bounds are scaled like monster HP (base class not preserved). |
| Per-player event instances | One event state at a time: Foul Potion notifies the event in progress only (FakeMerchant is never allowed in co-op anyway). |
| A few relics | PaelsWing (the choosing player of a card-reward alternative), ScrollBoxes (Neow eligibility uses the event's player), ArchaicTooth (offer preview text), Imbued / turn-number checks (shared turn number). |
| Shop cards | `MerchantCardEntry.Populate` is not preserved: the character and colorless rows draw from the pool for the player count (multiplayer-only cards in co-op, Well-Laid Plans only in single player), like every other `GetUnlockedCards(.., CardMultiplayerConstraint)` caller. |
| Beacon of Hope | Not checked against the C# (not preserved): each teammate gains half the block, rounded down (5 block gives 2). |
| Potions outside combat | Not checked against the C# (not preserved): a potion that can target a teammate (healing ones) can be thrown at them on the map too. |

## Possible next steps

- Port the synchronizers exactly if the original sources become available again
  (`.reference/src` on the machine the port was made on): treasure claiming, map and event votes,
  simultaneous screens; then extend `oracle/` to record two-player goldens (RNG seeding per slot,
  scaling formulas, map generation).
- Per-player turn numbers and extra turns, per-player event instances (core requests in
  `port/core_requests/mp-*.md`).
- `RelicBehavior::is_allowed_at_neow`, `on_card_reward_alternative` and `text_vars` receiving the
  player (mp-relics-b.md).
- Speed: a single-player step is about 20% slower than before the multiplayer work (fuzz: 25.6 vs
  21.0 µs/step); listener collection and the per-player lookups are the first places to look.
