// PORT-STATUS: stub
//! `EchoingSlash` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/EchoingSlash.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class EchoingSlash : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(10m, ValueProp.Move));
//     public EchoingSlash()
//         : base(1, CardType.Attack, CardRarity.Rare, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await using AttackContext attackContext = await AttackCommand.CreateContextAsync(CombatState, choiceContext, this);
//         int attackCount = 1;
//         while (attackCount > 0)
//         {
//             attackCount--;
//             IEnumerable<DamageResult> enumerable = await CreatureCmd.Damage(choiceContext, CombatState.HittableEnemies, DynamicVars.Damage, Owner.Creature, this);
//             attackContext.AddHit(enumerable);
//             attackCount += enumerable.Count((DamageResult r) => r.WasTargetKilled);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EchoingSlash;

impl Hooks<CardUid> for EchoingSlash {}

impl CardBehavior for EchoingSlash {
    fn ported(&self) -> bool {
        false
    }
}
