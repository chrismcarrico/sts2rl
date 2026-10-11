// PORT-STATUS: stub
//! `Cinder` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Cinder.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Cinder : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(18m, ValueProp.Move));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     public Cinder()
//         : base(2, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).WithAttackerAnim(Ironclad.GetHeavyAnimIfApplicable(Owner.Character), Ironclad.GetHeavyAttackDelayIfApplicable(Owner.Character))
//             .Targeting(cardPlay.Target)
//             .WithHitVfxNode((Creature t) => NFireBurstVfx.Create(t, 0.75f))
//             .Execute(choiceContext);
//         CardPile pile = PileType.Hand.GetPile(Owner);
//         CardModel cardModel = Owner.RunState.Rng.CombatCardSelection.NextItem(pile.Cards);
//         if (cardModel != null)
//         {
//             await CardCmd.Exhaust(choiceContext, cardModel);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(6m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Cinder;

impl Hooks<CardUid> for Cinder {}

impl CardBehavior for Cinder {
    fn ported(&self) -> bool {
        false
    }
}
