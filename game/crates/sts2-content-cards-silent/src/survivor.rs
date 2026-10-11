// PORT-STATUS: stub
//! `Survivor` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Survivor.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Survivor : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(8m, ValueProp.Move));
//     public Survivor()
//         : base(1, CardType.Skill, CardRarity.Basic, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         CardModel cardModel = (await CardSelectCmd.FromHandForDiscard(choiceContext, Owner, new CardSelectorPrefs(CardSelectorPrefs.DiscardSelectionPrompt, 1), null, this)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             await CardCmd.Discard(choiceContext, cardModel);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Survivor;

impl Hooks<CardUid> for Survivor {}

impl CardBehavior for Survivor {
    fn ported(&self) -> bool {
        false
    }
}
