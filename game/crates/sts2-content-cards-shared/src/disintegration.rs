// PORT-STATUS: done
//! `Disintegration` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Disintegration.cs`
//
// Other overrides: MaxUpgradeLevel, CanBeGeneratedInCombat
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Disintegration : CardModel, KnowledgeDemon.IChoosable
// {
//     public override int MaxUpgradeLevel => 0;
//     public override bool CanBeGeneratedInCombat => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<DisintegrationPower>(6m));
//     public Disintegration()
//         : base(-1, CardType.Status, CardRarity.Status, TargetType.None)
//     {
//     }
//     public async Task OnChosen()
//     {
//         await PowerCmd.Apply<DisintegrationPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars["DisintegrationPower"].BaseValue, Owner.Creature, this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Disintegration;

impl Hooks<CardUid> for Disintegration {}

// No `OnPlay`: the card is only offered by `KnowledgeDemon` (`KnowledgeDemon.IChoosable`).
impl CardBehavior for Disintegration {}

/// `OnChosen()` (`KnowledgeDemon.IChoosable`); see `port/core_requests/cards-shared.md` (`ichoosable-on-chosen`).
pub fn on_chosen(cx: &mut Cx, me: CardUid) -> R {
    let amount = cx.card(me).var(Var::DisintegrationPower);
    crate::helpers_cards_shared::apply_self(cx, me, PowerId::DisintegrationPower, amount)?;
    Ok(())
}
