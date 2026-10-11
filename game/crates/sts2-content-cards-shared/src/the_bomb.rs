// PORT-STATUS: stub
//! `TheBomb` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/TheBomb.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class TheBomb : CardModel
// {
//     private const string _turnsKey = "Turns";
//     private const string _bombDamageKey = "BombDamage";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("Turns", 3m),
//         new DynamicVar("BombDamage", 40m)
//     });
//     public TheBomb()
//         : base(2, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         (await PowerCmd.Apply<TheBombPower>(choiceContext, Owner.Creature, DynamicVars["Turns"].BaseValue, Owner.Creature, this)).SetDamage(DynamicVars["BombDamage"].BaseValue);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["BombDamage"].UpgradeValueBy(10m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheBomb;

impl Hooks<CardUid> for TheBomb {}

impl CardBehavior for TheBomb {
    fn ported(&self) -> bool {
        false
    }
}
