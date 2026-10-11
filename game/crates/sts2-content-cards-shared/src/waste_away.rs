// PORT-STATUS: stub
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

impl CardBehavior for WasteAway {
    fn ported(&self) -> bool {
        false
    }
}
