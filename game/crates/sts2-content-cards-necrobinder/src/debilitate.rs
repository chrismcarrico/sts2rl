// PORT-STATUS: stub
//! `Debilitate` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Debilitate.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Debilitate : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<VulnerablePower>(),
//         HoverTipFactory.FromPower<WeakPower>()
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(10m, ValueProp.Move),
//         new PowerVar<DebilitatePower>(2m)
//     });
//     public Debilitate()
//         : base(1, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         await PowerCmd.Apply<DebilitatePower>(choiceContext, cardPlay.Target, DynamicVars["DebilitatePower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//         DynamicVars["DebilitatePower"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Debilitate;

impl Hooks<CardUid> for Debilitate {}

impl CardBehavior for Debilitate {
    fn ported(&self) -> bool {
        false
    }
}
