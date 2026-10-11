// PORT-STATUS: stub
//! `Alchemize` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Alchemize.cs`
//
// Other overrides: CanBeGeneratedInCombat, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Alchemize : CardModel
// {
//     public override bool CanBeGeneratedInCombat => false;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public Alchemize()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await PotionCmd.TryToProcure(PotionFactory.CreateRandomPotionInCombat(Owner, Owner.RunState.Rng.CombatPotionGeneration).ToMutable(), Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Alchemize;

impl Hooks<CardUid> for Alchemize {}

impl CardBehavior for Alchemize {
    fn ported(&self) -> bool {
        false
    }
}
