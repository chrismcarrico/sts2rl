// PORT-STATUS: done
//! `BadLuck` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BadLuck.cs`
//
// Other overrides: CanBeGeneratedByModifiers, MaxUpgradeLevel, CanonicalKeywords, HasTurnEndInHandEffect, OnTurnEndInHand
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BadLuck : CardModel
// {
//     public override bool CanBeGeneratedByModifiers => false;
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlyArray<CardKeyword>(new CardKeyword[2]
//     {
//         CardKeyword.Eternal,
//         CardKeyword.Unplayable
//     });
//     public override bool HasTurnEndInHandEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HpLossVar(13m));
//     public BadLuck()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
//     protected override async Task OnTurnEndInHand(PlayerChoiceContext choiceContext)
//     {
//         await Cmd.Wait(0.25f);
//         await CreatureCmd.Damage(choiceContext, Owner.Creature, DynamicVars.HpLoss.BaseValue, ValueProp.Unblockable | ValueProp.Unpowered | ValueProp.Move, this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BadLuck;

impl Hooks<CardUid> for BadLuck {}

impl CardBehavior for BadLuck {
    fn on_turn_end_in_hand(&self, cx: &mut Cx, me: CardUid) -> R {
        let amount = cx.card(me).var(Var::HpLoss);
        crate::helpers_cards_shared::damage_self(cx, me, amount, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED | ValueProp::MOVE)
    }
}
