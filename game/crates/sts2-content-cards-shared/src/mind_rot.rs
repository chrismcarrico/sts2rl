// PORT-STATUS: stub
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

impl CardBehavior for MindRot {
    fn ported(&self) -> bool {
        false
    }
}
