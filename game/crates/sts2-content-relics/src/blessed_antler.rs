// PORT-STATUS: done
//! `BlessedAntler` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BlessedAntler.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy, BeforeHandDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BlessedAntler : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new EnergyVar(1),
//         new CardsVar(3)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips
//     {
//         get
//         {
//             List<IHoverTip> list = new List<IHoverTip>();
//             list.Add(HoverTipFactory.ForEnergy(this));
//             list.AddRange(HoverTipFactory.FromCardWithCardHoverTips<Dazed>());
//             return new _003C_003Ez__ReadOnlyList<IHoverTip>(list);
//         }
//     }
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         return amount + (decimal)DynamicVars.Energy.IntValue;
//     }
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             Flash();
//             List<CardModel> list = new List<CardModel>();
//             for (int i = 0; i < DynamicVars.Cards.IntValue; i++)
//             {
//                 list.Add(combatState.CreateCard<Dazed>(Owner));
//             }
//             CardCmd.PreviewCardPileAdd(await CardPileCmd.AddGeneratedCardsToCombat(list, PileType.Draw, Owner, CardPilePosition.Random));
//             await Cmd.Wait(3f);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BlessedAntler;

hooks! { impl Hooks<RelicRef> for BlessedAntler {
    fn modify_max_energy(&self, g: &Game, me: RelicRef, player: PlayerId, amount: Dec) -> Dec {
        // MP: `if (player != Owner) return amount;`
        if player != g.owner(me) {
            return amount;
        }
        amount + Dec::from_i32(g.relic_var(RelicId::BlessedAntler, Var::Energy).trunc_i32())
    }
    fn before_hand_draw(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player == Owner && Owner.PlayerCombatState.TurnNumber == 1)` (turns are shared)
        if player == cx.owner(_me) && cx.combat().turn_number == 1 {
            let mut list = Vec::new();
            for _ in 0..cx.relic_var(RelicId::BlessedAntler, Var::Cards).trunc_i32() {
                list.push(combat::create_card(cx.g, cx.owner(_me), CardId::Dazed));
            }
            CardPileCmd::add_generated_cards_to_combat(cx, &list, PileType::Draw, true, CardPilePosition::Random)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for BlessedAntler {}
