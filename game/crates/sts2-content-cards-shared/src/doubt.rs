// PORT-STATUS: stub
//! `Doubt` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Doubt.cs`
//
// Other overrides: MaxUpgradeLevel, CanonicalKeywords, HasTurnEndInHandEffect, OnTurnEndInHand
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Doubt : CardModel
// {
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<WeakPower>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<WeakPower>(1m));
//     public override bool HasTurnEndInHandEffect => true;
//     public Doubt()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
//     protected override async Task OnTurnEndInHand(PlayerChoiceContext choiceContext)
//     {
//         bool alreadyHasWeak = Owner.Creature.HasPower<WeakPower>();
//         PowerModel powerModel = await PowerCmd.Apply<WeakPower>(choiceContext, Owner.Creature, DynamicVars.Weak.BaseValue, null, this);
//         if (powerModel != null && !alreadyHasWeak)
//         {
//             powerModel.SkipNextDurationTick = true;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Doubt;

impl Hooks<CardUid> for Doubt {}

impl CardBehavior for Doubt {
    fn ported(&self) -> bool {
        false
    }
}
