// PORT-STATUS: stub
//! `RightHandHand` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/RightHandHand.cs`
//
// Hooks overridden in C#: AfterCardPlayedLate
// Other overrides: CanonicalTags, ShouldGlowRedInternal, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class RightHandHand : CardModel
// {
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.OstyAttack };
//     protected override bool ShouldGlowRedInternal => Owner.IsOstyMissing;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new OstyDamageVar(4m, ValueProp.Move),
//         new EnergyVar(2)
//     });
//     public RightHandHand()
//         : base(0, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         if (!Osty.CheckMissingWithAnim(Owner))
//         {
//             await DamageCmd.Attack(DynamicVars.OstyDamage.BaseValue).FromOsty(Owner.Osty, this).Targeting(cardPlay.Target)
//                 .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//                 .Execute(choiceContext);
//         }
//     }
//     public override async Task AfterCardPlayedLate(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner && cardPlay.Resources.EnergyValue >= DynamicVars.Energy.IntValue)
//         {
//             CardPile? pile = Pile;
//             if (pile != null && pile.Type == PileType.Discard)
//             {
//                 await CardPileCmd.Add(this, PileType.Hand);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.OstyDamage.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RightHandHand;

impl Hooks<CardUid> for RightHandHand {}

impl CardBehavior for RightHandHand {
    fn ported(&self) -> bool {
        false
    }
}
