# Core requests: multiplayer content pass, relics-event-a + relics-event-b

Each item is worked around in content and marked `// MP-APPROX:`; none changes single-player behaviour.

1. **`FilterForPlayerCount` in card-reward generation.** `run::rewards::create_one_for_reward` (and
   `factory::filter_for_player_count`, `factory::unlocked_cards`, `shop.rs:100`) always drop
   `MpConstraint::MultiplayerOnly` cards. C# `CardFactory.FilterForPlayerCount` keeps them when
   `Players.Count > 1` (and drops `SingleplayerOnly` cards then). With the current core,
   `MassiveScroll` (multiplayer only: its pool is *only* multiplayer-only cards) would panic
   ("couldn't generate a valid card"). Workaround: `helpers_relics_event_a::create_for_reward_for_player_count`,
   a copy of `create_for_reward_mut` with the player-count filter, used by `massive_scroll.rs`. Once the
   core filters by player count, `massive_scroll.rs` can go back to `rewards::create_for_reward` and the
   helper can be deleted. (This also affects co-op card rewards in general: multiplayer-only cards never
   appear in co-op rewards, shops or `GetUnlockedCards`-based pools.)

2. **`RelicBehavior::on_card_reward_alternative` does not receive the choosing player** (or the relic that
   added the alternative). `PaelsWing.OnSacrifice` acts on its `Owner`; `paels_wing.rs` takes the first
   player holding a PaelsWing (exact unless two players hold one). Suggested: pass `who: PlayerId` (from
   `select_card_reward_inner`) or carry the `RelicRef` in `CardRewardAlt::Custom`.

3. **`RelicBehavior::is_allowed_at_neow` does not receive the player** (`IsAllowedAtNeow(Player player)`).
   `ScrollBoxes` checks `CanGenerateBundles(player)` (the player's character pool); `scroll_boxes.rs` uses
   the running event's owner (`event::owner`, which is the player at Neow) and the first player outside an
   event. Suggested: `is_allowed_at_neow(&self, g, player)`.

4. **`RelicBehavior::text_vars` has no player for an unowned relic** (offer previews). `ArchaicTooth`'s
   StringVars come from the deck of the player the offer is for; before pickup `archaic_tooth.rs` reads the
   first player's deck. Display only.

5. **Per-player extra turns** (already marked MP-APPROX in `combat.rs`): `PaelsEye.AfterObtained` uses
   `CombatManager.IsPartOfPlayerTurn(Owner)`; with the engine's "everyone takes the extra turn" model,
   `paels_eye.rs` treats every player as part of every player turn.

Not mine, noticed in passing: `crates/sts2-content-events/src/lost_wisp.rs` (the LostWisp *event*, owned by
`events-a`) is listed by `mp_audit.py relics-event-a` because the audit finds files by class name and the
relic `LostWisp` shares it; its 4 `PlayerId::SOLO` placeholders are left to `events-a`. Likewise the audit
attributes `sts2-content-monsters/.../byrdpip.rs`, `paels_legion.rs` and `sts2-content-powers/.../diamond_diadem_power.rs`
to these packages by name (they have no open markers).
