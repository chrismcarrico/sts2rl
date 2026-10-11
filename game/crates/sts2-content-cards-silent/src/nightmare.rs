// PORT-STATUS: stub
//! `Nightmare` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Nightmare.cs`
//
// Other overrides: CanonicalKeywords, ExtraRunAssetPaths, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Nightmare : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<string> ExtraRunAssetPaths => NNightmareHandsVfx.AssetPaths;
//     public Nightmare()
//         : base(3, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         IEnumerable<CardModel> cards = await CardSelectCmd.FromHand(prefs: new CardSelectorPrefs(SelectionScreenPrompt, 1), context: choiceContext, player: Owner, filter: null, source: this);
//         if (TestMode.IsOff && LocalContext.IsMe(Owner))
//         {
//             NSmokyVignetteVfx child = NSmokyVignetteVfx.Create(new Color(0.8f, 0.3f, 0.8f, 0.66f), new Color(0f, 0f, 4f, 0.33f));
//             NGame.Instance.CurrentRunNode.GlobalUi.AddChildSafely(child);
//             NGame.Instance.CurrentRunNode.GlobalUi.AddChildSafely(NNightmareHandsVfx.Create());
//             await Cmd.CustomScaledWait(0.1f, 0.25f);
//         }
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         CardModel selectedCard = cards.FirstOrDefault();
//         if (selectedCard != null)
//         {
//             (await PowerCmd.Apply<NightmarePower>(choiceContext, Owner.Creature, 3m, Owner.Creature, this)).SetSelectedCard(selectedCard);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Nightmare;

impl Hooks<CardUid> for Nightmare {}

impl CardBehavior for Nightmare {
    fn ported(&self) -> bool {
        false
    }
}
