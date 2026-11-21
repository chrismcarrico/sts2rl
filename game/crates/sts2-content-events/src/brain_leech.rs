// PORT-STATUS: done
//! `BrainLeech` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/BrainLeech.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class BrainLeech : EventModel
// {
//     private const string _ripHpLossKey = "RipHpLoss";
//     private const string _rewardCountKey = "RewardCount";
//     private const string _cardChoiceCountKey = "CardChoiceCount";
//     private const string _fromCardChoiceCountKey = "FromCardChoiceCount";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[4]
//     {
//         new DamageVar("RipHpLoss", 5m, ValueProp.Unblockable | ValueProp.Unpowered),
//         new IntVar("RewardCount", 1m),
//         new IntVar("CardChoiceCount", 1m),
//         new IntVar("FromCardChoiceCount", 5m)
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.CurrentActIndex < 2;
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, ShareKnowledge, "BRAIN_LEECH.pages.INITIAL.options.SHARE_KNOWLEDGE"),
//             new EventOption(this, Rip, "BRAIN_LEECH.pages.INITIAL.options.RIP").ThatDoesDamage(DynamicVars["RipHpLoss"].BaseValue)
//         });
//     }
//     private async Task Rip()
//     {
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, (DamageVar)DynamicVars["RipHpLoss"], null, null);
//         for (int i = 0; i < DynamicVars["RewardCount"].IntValue; i++)
//         {
//             CardCreationOptions options = CardCreationOptions.ForNonCombatWithDefaultOdds(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(ModelDb.CardPool<ColorlessCardPool>())).WithFlags(CardCreationFlags.NoRarityModification | CardCreationFlags.NoCardPoolModifications);
//             CardReward item = new CardReward(options, 3, Owner);
//             await RewardsCmd.OfferCustom(Owner, new List<Reward>(1) { item });
//         }
//         SetEventFinished(L10NLookup("BRAIN_LEECH.pages.RIP.description"));
//     }
//     private async Task ShareKnowledge()
//     {
//         Player owner = Owner;
//         List<CardCreationResult> cards = CardFactory.CreateForReward(owner, DynamicVars["FromCardChoiceCount"].IntValue, CardCreationOptions.ForNonCombatWithDefaultOdds(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(owner.Character.CardPool))).ToList();
//         CardSelectorPrefs prefs = new CardSelectorPrefs(L10NLookup("BRAIN_LEECH.pages.SHARE_KNOWLEDGE.selectionScreenPrompt"), 1)
//         {
//             Cancelable = false
//         };
//         CardModel cardModel = (await CardSelectCmd.FromSimpleGridForRewards(new BlockingPlayerChoiceContext(), cards, Owner, prefs)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(cardModel, PileType.Deck));
//         }
//         SetEventFinished(L10NLookup("BRAIN_LEECH.pages.SHARE_KNOWLEDGE.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BrainLeech;

impl EventBehavior for BrainLeech {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "RipHpLoss", dec!(5));
        event::set_var(cx.g, "RewardCount", dec!(1));
        event::set_var(cx.g, "CardChoiceCount", dec!(1));
        event::set_var(cx.g, "FromCardChoiceCount", dec!(5));
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        g.act_index < 2
    }

    fn run(&self, cx: &mut Cx) -> R {
        let options = [
            EventOption::new("BRAIN_LEECH.pages.INITIAL.options.SHARE_KNOWLEDGE"),
            EventOption::new("BRAIN_LEECH.pages.INITIAL.options.RIP"),
        ];
        match event::choose_option(cx, PlayerId::SOLO, "BRAIN_LEECH.pages.INITIAL.description", &options)? {
            0 => {
                // ShareKnowledge
                let count = event::var_int(cx.g, "FromCardChoiceCount");
                let pool = cx.players[0].character.def().card_pool.expect("character has a card pool");
                let options = CardCreationOptions::for_non_combat_with_default_odds(vec![pool], CardFilter::None);
                let cards = rewards::create_for_reward(cx, PlayerId::SOLO, count as usize, &options)?;
                // `Cancelable = false`
                let card_model = CardSelectCmd::from_simple_grid_for_rewards(cx, PlayerId::SOLO, &cards, Prefs::source(1))?.first().copied();
                if let Some(c) = card_model {
                    CardPileCmd::add_to(cx, c, PileType::Deck)?;
                }
                event::finish(cx, "BRAIN_LEECH.pages.SHARE_KNOWLEDGE.description")
            }
            _ => {
                // Rip
                let hp_loss = event::var(cx.g, "RipHpLoss");
                CreatureCmd::damage_one(cx, cx.player_creature(), hp_loss, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None)?;
                let mut i = 0;
                while i < event::var_int(cx.g, "RewardCount") {
                    let options = CardCreationOptions::for_non_combat_with_default_odds(vec![CardPoolId::ColorlessCardPool], CardFilter::None)
                        .with_flags(CardCreationFlags::NO_RARITY_MODIFICATION | CardCreationFlags::NO_CARD_POOL_MODIFICATIONS);
                    rewards::offer_custom(cx, PlayerId::SOLO, vec![Reward::cards(options, 3)])?;
                    i += 1;
                }
                event::finish(cx, "BRAIN_LEECH.pages.RIP.description")
            }
        }
    }
}
