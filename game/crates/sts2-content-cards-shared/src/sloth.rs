// PORT-STATUS: done
//! `Sloth` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Sloth.cs`
//
// Other overrides: MaxUpgradeLevel, CanBeGeneratedInCombat
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Sloth : CardModel, KnowledgeDemon.IChoosable
// {
//     public override int MaxUpgradeLevel => 0;
//     public override bool CanBeGeneratedInCombat => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<SlothPower>(3m));
//     public Sloth()
//         : base(-1, CardType.Status, CardRarity.Status, TargetType.None)
//     {
//     }
//     public async Task OnChosen()
//     {
//         await PowerCmd.Apply<SlothPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars["SlothPower"].IntValue, Owner.Creature, this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Sloth;

impl Hooks<CardUid> for Sloth {}

// No `OnPlay`: the card is only offered by `KnowledgeDemon` (`KnowledgeDemon.IChoosable`).
impl CardBehavior for Sloth {}

/// `OnChosen()` (`KnowledgeDemon.IChoosable`); see `port/core_requests/cards-shared.md` (`ichoosable-on-chosen`).
pub fn on_chosen(cx: &mut Cx, me: CardUid) -> R {
    let amount = Dec::from_i32(cx.card(me).var_int(Var::SlothPower));
    crate::helpers_cards_shared::apply_self(cx, me, PowerId::SlothPower, amount)?;
    Ok(())
}
