// PORT-STATUS: done
//! `SwordBoomerang` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SwordBoomerang.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SwordBoomerang : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(3m, ValueProp.Move),
//         new RepeatVar(3)
//     });
//     public SwordBoomerang()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.RandomEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(DynamicVars.Repeat.IntValue).FromCard(this)
//             .TargetingRandomOpponents(CombatState)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Repeat.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SwordBoomerang;

impl Hooks<CardUid> for SwordBoomerang {}

impl CardBehavior for SwordBoomerang {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let hits = cx.card(me).var_int(Var::Repeat);
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(hits).from_card(me).targeting_random_opponents(true).execute(cx)?;
        Ok(())
    }
}
