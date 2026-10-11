// PORT-STATUS: done
//! `WasteAway` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/WasteAway.cs`
//
// Other overrides: CanBeGeneratedInCombat, MaxUpgradeLevel
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class WasteAway : CardModel, KnowledgeDemon.IChoosable
// {
//     public override bool CanBeGeneratedInCombat => false;
//     public override int MaxUpgradeLevel => 0;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<WasteAwayPower>(1m));
//     public WasteAway()
//         : base(-1, CardType.Status, CardRarity.Status, TargetType.None)
//     {
//     }
//     public async Task OnChosen()
//     {
//         await PowerCmd.Apply<WasteAwayPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars["WasteAwayPower"].IntValue, Owner.Creature, this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WasteAway;

impl Hooks<CardUid> for WasteAway {}

// No `OnPlay`: the card is only offered by `KnowledgeDemon` (`KnowledgeDemon.IChoosable`).
impl CardBehavior for WasteAway {}

/// `OnChosen()` (`KnowledgeDemon.IChoosable`); see `port/core_requests/cards-shared.md` (`ichoosable-on-chosen`).
pub fn on_chosen(cx: &mut Cx, me: CardUid) -> R {
    let amount = Dec::from_i32(cx.card(me).var_int(Var::WasteAwayPower));
    crate::helpers_cards_shared::apply_self(cx, me, PowerId::WasteAwayPower, amount)?;
    Ok(())
}
