// PORT-STATUS: stub
//! `Uproar` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Uproar.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Uproar : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(6m, ValueProp.Move));
//     public Uproar()
//         : base(2, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).WithHitCount(2)
//             .Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         CardModel cardModel = PileType.Draw.GetPile(Owner).Cards.Where((CardModel c) => c.Type == CardType.Attack && !c.Keywords.Contains(CardKeyword.Unplayable)).ToList().StableShuffle(Owner.RunState.Rng.Shuffle)
//             .FirstOrDefault();
//         if (cardModel == null)
//         {
//             cardModel = PileType.Draw.GetPile(Owner).Cards.Where((CardModel c) => c.Type == CardType.Attack).ToList().StableShuffle(Owner.RunState.Rng.Shuffle)
//                 .FirstOrDefault();
//         }
//         if (cardModel != null)
//         {
//             await CardCmd.AutoPlay(choiceContext, cardModel, null);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Uproar;

impl Hooks<CardUid> for Uproar {}

impl CardBehavior for Uproar {
    fn ported(&self) -> bool {
        false
    }
}
