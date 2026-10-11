# Core requests: monsters-underdocks

No class of this package is blocked. The two entries below are places where the engine cannot express
something the C# does; both are worked around without changing gameplay that this package can observe.

## 1. `after-attack-mutable-results` — affects `SuckPower` (power; owner `FossilStalker`)

C#: `SuckPower.AfterAttack(choiceContext, AttackCommand command)` does

```csharp
List<List<DamageResult>> list = command.Results.ToList();          // copies the OUTER list only
foreach (List<DamageResult> item in list) {
    foreach (DamageResult petHit in item.Where(r => r.Receiver.IsPet).ToList())
        item.RemoveAll(r => r.Receiver == petHit.Receiver.PetOwner?.Creature);   // mutates command.Results[i]
    ...
}
```

so when one hit produced a result for a pet (Osty) *and* one for its owner, the owner's `DamageResult`
is permanently removed from the command, and every `AfterAttack` listener that runs after `SuckPower`
sees the pruned `command.Results`.

The Rust hook is `after_attack(&self, cx, me, command: &AttackCommand)` (immutable), so `SuckPower`
prunes a copy. Its own Strength gain is exact; later listeners still see the unpruned results.

Wanted: either `after_attack(..., command: &mut AttackCommand)`, or (smaller) an interior way to drop
results, e.g. `AttackCommand::remove_results(&self, hit: usize, receiver: CreatureId)` backed by a `RefCell`.
Only matters with a Necrobinder pet in play against a Fossil Stalker.

## 2. `monster-should-disappear-from-doom-args` — affects `WaterfallGiant` (monster)

C#: `public override bool ShouldDisappearFromDoom => !Creature.HasPower<SteamEruptionPower>();`

`MonsterBehavior::should_disappear_from_doom(&self) -> bool` takes no `g`/`me`, so an instance-dependent
override cannot be written. In the C# the property is read only by `DoomPower.PlayVfx` (it picks the
death animation and a wait time), so it was dropped as presentation and nothing is blocked. If the
engine ever consults it, the signature should be
`fn should_disappear_from_doom(&self, g: &Game, me: CreatureId) -> bool`.
