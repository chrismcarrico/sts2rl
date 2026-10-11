// PORT-STATUS: done
//! `Conflagration` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Conflagration.cs`
//
// Other overrides: ExtraRunAssetPaths, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Conflagration : CardModel
// {
//     protected override IEnumerable<string> ExtraRunAssetPaths => NGroundFireVfx.AssetPaths;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(2m, ValueProp.Move),
//         new RepeatVar(4)
//     });
//     public Conflagration()
//         : base(1, CardType.Attack, CardRarity.Rare, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         IReadOnlyList<Creature> hittableEnemies = CombatState.HittableEnemies;
//         foreach (Creature item in hittableEnemies)
//         {
//             NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(NGroundFireVfx.Create(item));
//         }
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(DynamicVars.Repeat.IntValue).FromCard(this)
//             .TargetingAllOpponents(CombatState)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "heavy_attack.mp3")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Repeat.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Conflagration;

impl Hooks<CardUid> for Conflagration {}

impl CardBehavior for Conflagration {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        // `CombatState.HittableEnemies` is only read to spawn ground-fire VFX.
        let hits = cx.card(me).var_int(Var::Repeat);
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(hits).from_card(me).targeting_all_opponents(cx.g).execute(cx)?;
        Ok(())
    }
}
