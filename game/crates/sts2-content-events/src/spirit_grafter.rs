// PORT-STATUS: done
//! `SpiritGrafter` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/SpiritGrafter.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class SpiritGrafter : EventModel
// {
//     private const string _rejectionHpLossKey = "RejectionHpLoss";
//     private const string _letItInHealAmountKey = "LetItInHealAmount";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new HpLossVar("RejectionHpLoss", 10m),
//         new HealVar("LetItInHealAmount", 25m)
//     });
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, LetItIn, "SPIRIT_GRAFTER.pages.INITIAL.options.LET_IT_IN", HoverTipFactory.FromCardWithCardHoverTips<Metamorphosis>()),
//             new EventOption(this, Rejection, "SPIRIT_GRAFTER.pages.INITIAL.options.REJECTION").ThatDoesDamage(DynamicVars["RejectionHpLoss"].BaseValue)
//         });
//     }
//     private async Task LetItIn()
//     {
//         await CreatureCmd.Heal(Owner.Creature, DynamicVars["LetItInHealAmount"].BaseValue);
//         CardModel card = Owner.RunState.CreateCard<Metamorphosis>(Owner);
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(card, PileType.Deck));
//         SetEventFinished(L10NLookup("SPIRIT_GRAFTER.pages.LET_IT_IN.description"));
//     }
//     private async Task Rejection()
//     {
//         CardModel cardModel = (await CardSelectCmd.FromDeckForUpgrade(Owner, new CardSelectorPrefs(CardSelectorPrefs.UpgradeSelectionPrompt, 1))).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardCmd.Upgrade(cardModel);
//         }
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars["RejectionHpLoss"].BaseValue, ValueProp.Unblockable | ValueProp.Unpowered, null, null);
//         SetEventFinished(L10NLookup("SPIRIT_GRAFTER.pages.REJECTION.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_b::hp_loss;

pub struct SpiritGrafter;

impl EventBehavior for SpiritGrafter {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "RejectionHpLoss", dec!(10));
        event::set_var(cx.g, "LetItInHealAmount", dec!(25));
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let options =
            [EventOption::new("SPIRIT_GRAFTER.pages.INITIAL.options.LET_IT_IN"), EventOption::new("SPIRIT_GRAFTER.pages.INITIAL.options.REJECTION")];
        match event::choose_option(cx, PlayerId::SOLO, "SPIRIT_GRAFTER.pages.INITIAL.description", &options)? {
            0 => {
                // LetItIn
                let heal = event::var(cx.g, "LetItInHealAmount");
                CreatureCmd::heal(cx, cx.player_creature(), heal)?;
                let card = run::create_card(cx.g, PlayerId::SOLO, CardId::Metamorphosis);
                CardPileCmd::add_to(cx, card, PileType::Deck)?;
                event::finish(cx, "SPIRIT_GRAFTER.pages.LET_IT_IN.description")
            }
            _ => {
                // Rejection
                let card_model = CardSelectCmd::from_deck_for_upgrade(cx, PlayerId::SOLO, Prefs::upgrade(1))?.first().copied();
                if let Some(c) = card_model {
                    CardCmd::upgrade(cx.g, c);
                }
                let loss = event::var(cx.g, "RejectionHpLoss");
                hp_loss(cx, loss)?;
                event::finish(cx, "SPIRIT_GRAFTER.pages.REJECTION.description")
            }
        }
    }
}
