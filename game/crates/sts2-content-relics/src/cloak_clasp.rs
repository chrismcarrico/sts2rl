// PORT-STATUS: done
//! `CloakClasp` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/CloakClasp.cs`
//
// Hooks overridden in C#: BeforeSideTurnEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class CloakClasp : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(1m, ValueProp.Unpowered));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task BeforeSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner.Creature))
//         {
//             IReadOnlyList<CardModel> cards = PileType.Hand.GetPile(Owner).Cards;
//             if (cards.Count != 0)
//             {
//                 int num = (int)((decimal)cards.Count * DynamicVars.Block.BaseValue);
//                 Flash();
//                 await CreatureCmd.GainBlock(Owner.Creature, num, ValueProp.Unpowered, null);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CloakClasp;

hooks! { impl Hooks<RelicRef> for CloakClasp {
    fn before_side_turn_end(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(_me)) {
            // MP: `PileType.Hand.GetPile(Owner)`
            let count = cx.pc(cx.owner(_me)).hand.len() as i32;
            if count != 0 {
                let num = (Dec::from_i32(count) * cx.relic_var(RelicId::CloakClasp, Var::Block)).trunc_i32();
                CreatureCmd::gain_block(cx, cx.owner_creature(_me), Dec::from_i32(num), ValueProp::UNPOWERED, None)?;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for CloakClasp {}
