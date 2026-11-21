// PORT-STATUS: done
//! `CentennialPuzzle` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/CentennialPuzzle.cs`
//
// Hooks overridden in C#: AfterDamageReceived, AfterCombatEnd
// Other overrides: Rarity, FlashSfx
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class CentennialPuzzle : RelicModel
// {
//     private bool _usedThisCombat;
//     public override RelicRarity Rarity => RelicRarity.Common;
//     public override string FlashSfx => "event:/sfx/ui/relic_activate_draw";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public bool UsedThisCombat
//     {
//         get
//         {
//             return _usedThisCombat;
//         }
//         private set
//         {
//             if (_usedThisCombat != value)
//             {
//                 AssertMutable();
//                 _usedThisCombat = value;
//             }
//         }
//     }
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (CombatManager.Instance.IsInProgress && target == Owner.Creature && result.UnblockedDamage > 0 && !UsedThisCombat)
//         {
//             Flash();
//             UsedThisCombat = true;
//             for (int i = 0; (decimal)i < DynamicVars.Cards.BaseValue; i++)
//             {
//                 await CardPileCmd.Draw(choiceContext, Owner);
//             }
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         UsedThisCombat = false;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CentennialPuzzle;

/// `_usedThisCombat`
const USED_THIS_COMBAT: usize = 0;

hooks! { impl Hooks<RelicRef> for CentennialPuzzle {
    fn after_damage_received(&self, cx: &mut Cx, me: RelicRef, target: CreatureId, result: &DamageResult, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if hook::in_progress(cx.g) && target == cx.owner_creature(me) && result.unblocked_damage > 0 && cx.relic(me).unwrap().state[USED_THIS_COMBAT] == 0 {
            cx.relic_mut(me).unwrap().state[USED_THIS_COMBAT] = 1;
            let cards = cx.relic_var(RelicId::CentennialPuzzle, Var::Cards);
            let mut i = 0;
            while Dec::from_i32(i) < cards {
                CardPileCmd::draw_one(cx, cx.owner(me))?;
                i += 1;
            }
        }
        Ok(())
    }

    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).unwrap().state[USED_THIS_COMBAT] = 0;
        Ok(())
    }
}}

impl RelicBehavior for CentennialPuzzle {}
