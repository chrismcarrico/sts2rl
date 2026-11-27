// PORT-STATUS: done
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
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let cards = CardSelectCmd::from_hand(cx, cx.owner(me), Prefs::source(1), None, ModelRef::Card(me))?;
        // MP-OK: `TestMode.IsOff && LocalContext.IsMe(Owner)` only gates VFX/animation.
        if let Some(&selected_card) = cards.first() {
            let p = cx.owner_creature(me);
            // C# dereferences the result unconditionally; `Apply` only returns null when the combat is
            // ending or the owner cannot receive powers, where the C# would throw.
            if let Some(power) = PowerCmd::apply(cx, PowerId::NightmarePower, p, Dec::from_i32(3), Some(p), Some(me))? {
                // NightmarePower.SetSelectedCard(card): stores a clone without its affliction in `Data.selectedCard`.
                let card_model = card::create_clone(cx.g, selected_card);
                CardCmd::clear_affliction(cx.g, card_model);
                cx.power_mut(power).card = Some(card_model);
            }
        }

        Ok(())
    }
}
