// PORT-STATUS: done
//! `FuneraryMask` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FuneraryMask.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FuneraryMask : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<Soul>();
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             Flash();
//             for (int i = 0; (decimal)i < DynamicVars.Cards.BaseValue; i++)
//             {
//                 CardModel card = combatState.CreateCard(ModelDb.Card<Soul>(), Owner);
//                 CardCmd.PreviewCardPileAdd(await CardPileCmd.AddGeneratedCardToCombat(card, PileType.Draw, Owner, CardPilePosition.Random));
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FuneraryMask;

hooks! { impl Hooks<RelicRef> for FuneraryMask {
    fn before_hand_draw(&self, cx: &mut Cx, me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player == Owner && Owner.PlayerCombatState.TurnNumber == 1)` (turns are shared)
        if player == cx.owner(me) && cx.combat().turn_number == 1 {
            let cards = cx.relic_var(RelicId::FuneraryMask, Var::Cards);
            let mut i = 0;
            while Dec::from_i32(i) < cards {
                let card = combat::create_card(cx.g, cx.owner(me), CardId::Soul);
                CardPileCmd::add_generated_card_to_combat(cx, card, PileType::Draw, true, CardPilePosition::Random)?;
                i += 1;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for FuneraryMask {}
