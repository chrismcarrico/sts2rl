// PORT-STATUS: done
//! `RadiantPearl` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RadiantPearl.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RadiantPearl : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips
//     {
//         get
//         {
//             List<IHoverTip> list = new List<IHoverTip>();
//             list.Add(HoverTipFactory.ForEnergy(this));
//             list.AddRange(HoverTipFactory.FromCardWithCardHoverTips<Luminesce>());
//             return new _003C_003Ez__ReadOnlyList<IHoverTip>(list);
//         }
//     }
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             List<CardModel> list = new List<CardModel>();
//             for (int i = 0; i < DynamicVars.Cards.IntValue; i++)
//             {
//                 list.Add(Owner.Creature.CombatState.CreateCard<Luminesce>(Owner));
//             }
//             await CardPileCmd.AddGeneratedCardsToCombat(list, PileType.Hand, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RadiantPearl;

hooks! { impl Hooks<RelicRef> for RadiantPearl {
    fn before_hand_draw(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player == Owner && Owner.PlayerCombatState.TurnNumber == 1)`
        if player == cx.owner(_me) && cx.combat().turn_number == 1 {
            let mut list: Vec<CardUid> = Vec::new();
            for _ in 0..cx.relic_var(RelicId::RadiantPearl, Var::Cards).trunc_i32() {
                list.push(combat::create_card(cx.g, cx.owner(_me), CardId::Luminesce));
            }
            CardPileCmd::add_generated_cards_to_combat(cx, &list, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for RadiantPearl {}
