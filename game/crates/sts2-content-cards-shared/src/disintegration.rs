// PORT-STATUS: stub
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

impl CardBehavior for Disintegration {
    fn ported(&self) -> bool {
        false
    }
}
