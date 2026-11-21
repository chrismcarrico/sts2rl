# Core requests: multiplayer content pass (powers-shared, misc, monster packages)

Each item is marked `// MP-APPROX:` at its use site.

1. **Per-player extra combat rewards** (`CombatRoom.AddExtraReward(Player, Reward)`).
   `run::add_extra_reward(g, reward)` keeps one list for the room, and `GoldReward(amount, player, ...)`
   has no player. Needed by `SwipePower.BeforeDeath` (stolen card returned to `Target.Player`) and
   `HeistPower.BeforeDeath` (stolen gold returned to `Target.Player`). Request:
   `run::add_extra_reward_for(g, p: PlayerId, reward)` and a player on `Reward::Gold`, offered only
   to that player's reward screen.

2. **Per-player event instances** (`EventSynchronizer.GetEventForPlayer(player)`).
   `FoulPotion` (thrown at the FakeMerchant) calls `FakeMerchant.FoulPotionThrown` on every player's
   instance of the event; the engine has one event per room, notified once (`event::foul_potion_thrown`).

3. **Per-player turn number** (`Player.PlayerCombatState.TurnNumber`).
   `Imbued.AfterAutoPrePlayPhaseEntered` checks the player's own turn number; the engine keeps
   `combat().turn_number` for the fight (identical while every player takes every turn, which is
   always the case today).

4. **`DecimillipedeSegment.AfterAddedToRoom` C#** (base class, not in any header).
   `helpers_monsters_hive::segment_after_added_to_room` scales the HP wrap bounds
   (`MaxInitialHp` / `MinInitialHp`) with `ScaleHpForMultiplayer`; please confirm against the C#.

5. **Base `PowerModel.GetScaledAmountForMultiplayer` / its call site in `PowerCmd.Apply`.**
   `BufferPower` overrides `GetScaledAmountForMultiplayer` without overriding
   `ShouldScaleInMultiplayer`; the port lets the override decide (the engine calls it for every
   power an enemy receives in multiplayer). If the C# call site is gated on
   `ShouldScaleInMultiplayer`, Buffer must not scale.
