// PORT-STATUS: stub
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

impl CardBehavior for Sloth {
    fn ported(&self) -> bool {
        false
    }
}
