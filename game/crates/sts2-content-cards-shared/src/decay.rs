// PORT-STATUS: done
//! `Decay` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Decay.cs`
//
// Other overrides: MaxUpgradeLevel, CanonicalKeywords, HasTurnEndInHandEffect, OnTurnEndInHand
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Decay : CardModel
// {
//     public override int MaxUpgradeLevel => 0;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(2m, ValueProp.Unpowered | ValueProp.Move));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     public override bool HasTurnEndInHandEffect => true;
//     public Decay()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
//     protected override async Task OnTurnEndInHand(PlayerChoiceContext choiceContext)
//     {
//         await CreatureCmd.Damage(choiceContext, Owner.Creature, DynamicVars.Damage, this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Decay;

impl Hooks<CardUid> for Decay {}

impl CardBehavior for Decay {
    fn on_turn_end_in_hand(&self, cx: &mut Cx, me: CardUid) -> R {
        crate::helpers_cards_shared::damage_self_var(cx, me, Var::Damage)
    }
}
