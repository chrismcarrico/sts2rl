// PORT-STATUS: done
//! `CallOfTheVoidPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CallOfTheVoidPower.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CallOfTheVoidPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Ethereal));
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player != Owner.Player)
//         {
//             return;
//         }
//         IReadOnlyList<CardModel> readOnlyList = Owner.Player.Character.CardPool.GetUnlockedCards(player.UnlockState, player.RunState.CardMultiplayerConstraint).Where((CardModel c) =>
//         {
//             CardRarity rarity = c.Rarity;
//             bool flag = ((rarity == CardRarity.Basic || rarity == CardRarity.Ancient) ? true : false);
//             return !flag;
//         }).ToList();
//         if (readOnlyList.Count > 0)
//         {
//             CardModel[] array = new CardModel[Amount];
//             Rng combatCardGeneration = Owner.Player.RunState.Rng.CombatCardGeneration;
//             for (int num = 0; num < Amount; num++)
//             {
//                 CardCmd.ApplyKeyword(array[num] = CardFactory.GetDistinctForCombat(player, readOnlyList, 1, combatCardGeneration).First(), CardKeyword.Ethereal);
//             }
//             Flash();
//             await CardPileCmd.AddGeneratedCardsToCombat(array, PileType.Hand, Owner.Player);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CallOfTheVoidPower;

hooks! { impl Hooks<PowerRef> for CallOfTheVoidPower {
    fn before_hand_draw(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player != Owner.Player) return;`
        if cx.player_of(me.owner) != Some(player) {
            return Ok(());
        }
        let pool: Vec<CardId> =
            CardFactory::character_cards(cx.g, player).into_iter().filter(|c| !matches!(c.def().rarity, CardRarity::Basic | CardRarity::Ancient)).collect();
        if !pool.is_empty() {
            let amount = cx.power(me).amount;
            let mut array: Vec<CardUid> = Vec::new();
            for _ in 0..amount {
                // `GetDistinctForCombat(player, pool, 1, rng).First()`: one whole-pool shuffle per card.
                let card = CardFactory::get_distinct_for_combat(cx.g, player, &pool, 1, Stream::CombatCardGeneration).into_iter().next().expect("First()");
                CardCmd::apply_keyword(cx.g, card, Keywords::ETHEREAL);
                array.push(card);
            }
            CardPileCmd::add_generated_cards_to_combat(cx, &array, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for CallOfTheVoidPower {}
