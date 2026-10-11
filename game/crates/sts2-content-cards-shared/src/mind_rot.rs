// PORT-STATUS: done
//! `MindRot` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/MindRot.cs`
//
// Other overrides: CanBeGeneratedInCombat, MaxUpgradeLevel
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class MindRot : CardModel, KnowledgeDemon.IChoosable
// {
//     public override bool CanBeGeneratedInCombat => false;
//     public override int MaxUpgradeLevel => 0;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<MindRotPower>(1m));
//     public MindRot()
//         : base(-1, CardType.Status, CardRarity.Status, TargetType.None)
//     {
//     }
//     public async Task OnChosen()
//     {
//         await PowerCmd.Apply<MindRotPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars["MindRotPower"].IntValue, Owner.Creature, this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MindRot;

impl Hooks<CardUid> for MindRot {}

// No `OnPlay`: the card is only offered by `KnowledgeDemon` (`KnowledgeDemon.IChoosable`).
impl CardBehavior for MindRot {}

/// `OnChosen()` (`KnowledgeDemon.IChoosable`); see `port/core_requests/cards-shared.md` (`ichoosable-on-chosen`).
pub fn on_chosen(cx: &mut Cx, me: CardUid) -> R {
    let amount = Dec::from_i32(cx.card(me).var_int(Var::MindRotPower));
    crate::helpers_cards_shared::apply_self(cx, me, PowerId::MindRotPower, amount)?;
    Ok(())
}
