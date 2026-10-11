// PORT-STATUS: stub
//! `Toxic` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Toxic.cs`
//
// Other overrides: MaxUpgradeLevel, CanonicalKeywords, HasTurnEndInHandEffect, OnTurnEndInHand
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Toxic : CardModel
// {
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(5m, ValueProp.Unpowered | ValueProp.Move));
//     public override bool HasTurnEndInHandEffect => true;
//     public Toxic()
//         : base(1, CardType.Status, CardRarity.Status, TargetType.None)
//     {
//     }
//     protected override async Task OnTurnEndInHand(PlayerChoiceContext choiceContext)
//     {
//         await CreatureCmd.Damage(choiceContext, Owner.Creature, DynamicVars.Damage, this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Toxic;

impl Hooks<CardUid> for Toxic {}

impl CardBehavior for Toxic {
    fn ported(&self) -> bool {
        false
    }
}
