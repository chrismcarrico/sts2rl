// PORT-STATUS: stub
//! `Pillage` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Pillage.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Pillage : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(6m, ValueProp.Move));
//     public Pillage()
//         : base(1, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         CardModel cardModel;
//         do
//         {
//             cardModel = await CardPileCmd.Draw(choiceContext, Owner);
//         }
//         while (cardModel != null && cardModel.Type == CardType.Attack && CardPile.GetCards(Owner, PileType.Hand).Count() < CardPile.MaxCardsInHand);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Pillage;

impl Hooks<CardUid> for Pillage {}

impl CardBehavior for Pillage {
    fn ported(&self) -> bool {
        false
    }
}
