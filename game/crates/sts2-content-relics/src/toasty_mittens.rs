// PORT-STATUS: done
//! `ToastyMittens` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ToastyMittens.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ToastyMittens : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<StrengthPower>(1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromKeyword(CardKeyword.Exhaust),
//         HoverTipFactory.FromPower<StrengthPower>()
//     });
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player != Owner.Creature.Player)
//         {
//             return;
//         }
//         Flash();
//         await CardPileCmd.ShuffleIfNecessary(choiceContext, Owner);
//         IReadOnlyList<CardModel> cards = PileType.Draw.GetPile(player).Cards;
//         CardModel cardModel = null;
//         if (Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             cardModel = cards.FirstOrDefault((CardModel c) => !c.Keywords.Contains(CardKeyword.Innate));
//         }
//         if (cardModel == null)
//         {
//             cardModel = cards.FirstOrDefault();
//         }
//         if (cardModel != null)
//         {
//             await CardCmd.Exhaust(choiceContext, cardModel);
//         }
//         await PowerCmd.Apply<StrengthPower>(choiceContext, player.Creature, DynamicVars.Strength.BaseValue, player.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ToastyMittens;

hooks! { impl Hooks<RelicRef> for ToastyMittens {
    fn before_hand_draw(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player != Owner.Creature.Player) return;`
        if player != cx.owner(_me) {
            return Ok(());
        }
        CardPileCmd::shuffle_if_necessary(cx, cx.owner(_me))?;
        // MP: `PileType.Draw.GetPile(player)`
        let cards: Vec<CardUid> = cx.pc(player).draw.clone();
        let mut card_model: Option<CardUid> = None;
        if cx.combat().turn_number == 1 {
            card_model = cards.iter().copied().find(|c| !card::has_keyword(cx.g, *c, Keywords::INNATE));
        }
        if card_model.is_none() {
            card_model = cards.first().copied();
        }
        if let Some(c) = card_model {
            CardCmd::exhaust(cx, c, false)?;
        }
        let owner = cx.owner_creature(_me);
        PowerCmd::apply(cx, PowerId::StrengthPower, owner, cx.relic_var(RelicId::ToastyMittens, Var::StrengthPower), Some(owner), None)?;
        Ok(())
    }
}}

impl RelicBehavior for ToastyMittens {}
