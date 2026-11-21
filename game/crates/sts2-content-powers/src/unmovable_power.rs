// PORT-STATUS: done
//! `UnmovablePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/UnmovablePower.cs`
//
// Hooks overridden in C#: ModifyBlockMultiplicative
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class UnmovablePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override decimal ModifyBlockMultiplicative(Creature target, decimal block, ValueProp props, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         if (target.IsMonster)
//         {
//             return 1m;
//         }
//         if (!props.IsCardOrMonsterMove())
//         {
//             return 1m;
//         }
//         if (cardSource != null && cardSource.Owner.Creature != Owner)
//         {
//             return 1m;
//         }
//         int num = CombatManager.Instance.History.Entries.OfType<BlockGainedEntry>().Count((BlockGainedEntry e) => e.HappenedThisTurn(CombatState) && e.Actor == target && e.Props.IsCardOrMonsterMove() && e.CardPlay != cardPlay);
//         if (num >= Amount)
//         {
//             return 1m;
//         }
//         return 2m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct UnmovablePower;

hooks! { impl Hooks<PowerRef> for UnmovablePower {
    fn modify_block_multiplicative(&self, g: &Game, me: PowerRef, target: CreatureId, _block: Dec, props: ValueProp, card_source: Option<CardUid>, play: Option<&CardPlay>) -> Dec {
        if g.creature(target).is_monster() {
            return Dec::ONE;
        }
        if !props.is_card_or_monster_move() {
            return Dec::ONE;
        }
        // MP: `cardSource != null && cardSource.Owner.Creature != Owner`
        if card_source.is_some_and(|c| g.owner_creature(c) != me.owner) {
            return Dec::ONE;
        }
        let play_serial = play.map(|p| p.serial);
        let num = g
            .history()
            .iter()
            .filter(|e| match &e.kind {
                HistoryKind::BlockGained { props: p, play: entry_play, .. } => {
                    e.happened_this_turn(g) && e.actor == Some(target) && p.is_card_or_monster_move() && *entry_play != play_serial
                }
                _ => false,
            })
            .count() as i32;
        if num >= g.power(me).amount {
            return Dec::ONE;
        }
        dec!(2)
    }
}}

impl PowerBehavior for UnmovablePower {}
