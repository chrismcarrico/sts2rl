// PORT-STATUS: done
//! `ChoicesParadox` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ChoicesParadox.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ChoicesParadox : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(5));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Retain));
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Owner || Owner.PlayerCombatState.TurnNumber != 1)
//         {
//             return;
//         }
//         Flash();
//         List<CardModel> list = CardFactory.GetDistinctForCombat(Owner, Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint), DynamicVars.Cards.IntValue, Owner.RunState.Rng.CombatCardGeneration).ToList();
//         if (list.Count == 0)
//         {
//             string text = "ChoicesParadox generated no cards for selection. Returning early to prevent softlock.";
//             Log.Error(text);
//             SentryService.CaptureException(new SoftlockException(text));
//             return;
//         }
//         foreach (CardModel item in list)
//         {
//             CardCmd.ApplyKeyword(item, CardKeyword.Retain);
//         }
//         foreach (CardModel item2 in await CardSelectCmd.FromSimpleGrid(choiceContext, list, Owner, new CardSelectorPrefs(RelicModel.L10NLookup("CHOICES_PARADOX.selectionScreenPrompt"), 1)))
//         {
//             await CardPileCmd.AddGeneratedCardToCombat(item2, PileType.Hand, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ChoicesParadox;

hooks! { impl Hooks<RelicRef> for ChoicesParadox {
    fn after_player_turn_start(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player != Owner || Owner.PlayerCombatState.TurnNumber != 1) return;`
        if player != cx.owner(_me) || cx.combat().turn_number != 1 {
            return Ok(());
        }
        let pool = CardFactory::character_cards(cx.g, cx.owner(_me));
        let count = cx.relic_var(RelicId::ChoicesParadox, Var::Cards).trunc_i32();
        let list = CardFactory::get_distinct_for_combat(cx.g, cx.owner(_me), &pool, count as usize, Stream::CombatCardGeneration);
        if list.is_empty() {
            return Ok(());
        }
        for &item in &list {
            CardCmd::apply_keyword(cx.g, item, Keywords::RETAIN);
        }
        let chosen = CardSelectCmd::from_simple_grid(cx, cx.owner(_me), &list, Prefs::source(1))?;
        for item in chosen {
            CardPileCmd::add_generated_card_to_combat(cx, item, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for ChoicesParadox {}
