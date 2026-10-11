// PORT-STATUS: stub
//! `CreativeAi` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/CreativeAi.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class CreativeAi : CardModel
// {
//     private const string _creativeAiKey = "CreativeAi";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("CreativeAi", 1m));
//     public CreativeAi()
//         : base(3, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<CreativeAiPower>(choiceContext, Owner.Creature, DynamicVars["CreativeAi"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CreativeAi;

impl Hooks<CardUid> for CreativeAi {}

impl CardBehavior for CreativeAi {
    fn ported(&self) -> bool {
        false
    }
}
