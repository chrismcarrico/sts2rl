// PORT-STATUS: done
//! `Beckon` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Beckon.cs`
//
// Other overrides: MaxUpgradeLevel, HasTurnEndInHandEffect, OnTurnEndInHand
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Beckon : CardModel
// {
//     public override int MaxUpgradeLevel => 0;
//     public override bool HasTurnEndInHandEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HpLossVar(6m));
//     public Beckon()
//         : base(1, CardType.Status, CardRarity.Status, TargetType.None)
//     {
//     }
//     protected override async Task OnTurnEndInHand(PlayerChoiceContext choiceContext)
//     {
//         await CreatureCmd.Damage(choiceContext, Owner.Creature, DynamicVars.HpLoss.BaseValue, ValueProp.Unblockable | ValueProp.Unpowered | ValueProp.Move, this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Beckon;

impl Hooks<CardUid> for Beckon {}

impl CardBehavior for Beckon {
    fn on_turn_end_in_hand(&self, cx: &mut Cx, me: CardUid) -> R {
        let amount = cx.card(me).var(Var::HpLoss);
        crate::helpers_cards_shared::damage_self(cx, me, amount, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED | ValueProp::MOVE)
    }
}
