// PORT-STATUS: done
//! `BoneTea` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BoneTea.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity, IsUsedUp, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BoneTea : RelicModel
// {
//     private const string _combatsKey = "Combats";
//     private int _combatsLeft = 1;
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override bool IsUsedUp => CombatsLeft <= 0;
//     public override bool ShowCounter => false;
//     public override int DisplayAmount => Math.Max(0, CombatsLeft);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Combats", CombatsLeft));
//     [SavedProperty]
//     public int CombatsLeft
//     {
//         get
//         {
//             return _combatsLeft;
//         }
//         set
//         {
//             AssertMutable();
//             _combatsLeft = value;
//             DynamicVars["Combats"].BaseValue = _combatsLeft;
//             InvokeDisplayAmountChanged();
//             if (IsUsedUp)
//             {
//                 Status = RelicStatus.Disabled;
//             }
//         }
//     }
//     public override Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (IsUsedUp)
//         {
//             return Task.CompletedTask;
//         }
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         if (Owner.PlayerCombatState.TurnNumber > 1)
//         {
//             return Task.CompletedTask;
//         }
//         foreach (CardModel card in PileType.Hand.GetPile(Owner).Cards)
//         {
//             CardCmd.Upgrade(card);
//         }
//         CombatsLeft--;
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BoneTea;

/// `_combatsLeft` is `INITIAL_COMBATS - state[COMBATS_USED]` (the field starts at 1, slots start at 0).
pub const COMBATS_USED: usize = 0;
const INITIAL_COMBATS: i32 = 1;

fn combats_left(g: &Game, me: RelicRef) -> i32 {
    INITIAL_COMBATS - g.relic(me).map_or(0, |r| r.state[COMBATS_USED])
}

hooks! { impl Hooks<RelicRef> for BoneTea {
    fn after_side_turn_start(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if combats_left(cx.g, me) <= 0 {
            return Ok(());
        }
        if !participants.contains(&cx.owner_creature(me)) {
            return Ok(());
        }
        if cx.combat().turn_number > 1 {
            return Ok(());
        }
        // MP: `Owner`'s hand
        let hand = cx.pc(cx.owner(me)).hand.clone();
        for card in hand {
            CardCmd::upgrade(cx.g, card);
        }
        cx.relic_mut(me).expect("relic").state[COMBATS_USED] += 1;
        Ok(())
    }
}}

impl RelicBehavior for BoneTea {
    /// `DynamicVars["Combats"].BaseValue = _combatsLeft`
    fn text_vars(&self, _g: &Game, inst: Option<&RelicInst>) -> Vec<(&'static str, sts2_core::view::TextVar)> {
        vec![("Combats", sts2_core::view::TextVar::Int(INITIAL_COMBATS - inst.map_or(0, |r| r.state[COMBATS_USED])))]
    }
    fn is_used_up(&self, g: &Game, me: RelicRef) -> bool {
        combats_left(g, me) <= 0
    }
}
