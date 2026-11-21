// PORT-STATUS: done
//! `BeaconOfHopePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BeaconOfHopePower.cs`
//
// Hooks overridden in C#: AfterBlockGained
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BeaconOfHopePower : PowerModel
// {
//     private bool _hasAlreadyBeenGivenBlock;
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     private bool HasAlreadyBeenGivenBlock
//     {
//         get
//         {
//             return _hasAlreadyBeenGivenBlock;
//         }
//         set
//         {
//             AssertMutable();
//             _hasAlreadyBeenGivenBlock = value;
//         }
//     }
//     public override async Task AfterBlockGained(Creature creature, decimal amount, ValueProp props, CardModel? cardSource)
//     {
//         if (amount < 1m || creature != Owner || CombatState.CurrentSide != Owner.Side || HasAlreadyBeenGivenBlock)
//         {
//             return;
//         }
//         decimal amountToGive = amount * 0.5m;
//         if (amountToGive < 1m)
//         {
//             return;
//         }
//         IEnumerable<Creature> enumerable = from c in CombatState.GetTeammatesOf(Owner)
//             where c != null && c.IsAlive && c.IsPlayer && c.Player.Creature != Owner
//             select c;
//         HasAlreadyBeenGivenBlock = true;
//         foreach (Creature item in enumerable)
//         {
//             await CreatureCmd.GainBlock(item, amountToGive, ValueProp.Unpowered, null);
//         }
//         HasAlreadyBeenGivenBlock = false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// `_hasAlreadyBeenGivenBlock`
const HAS_ALREADY_BEEN_GIVEN_BLOCK: usize = 0;

pub struct BeaconOfHopePower;

// Only applied by the multiplayer-only `BeaconOfHope`; ported literally. In single player the
// owner has no other player among its teammates, so no block is ever given.
hooks! { impl Hooks<PowerRef> for BeaconOfHopePower {
    fn after_block_gained(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, amount: Dec, _props: ValueProp, _card_source: Option<CardUid>) -> R {
        if amount < Dec::ONE
            || creature != me.owner
            || cx.combat().side != cx.creature(me.owner).side
            || cx.power(me).data[HAS_ALREADY_BEEN_GIVEN_BLOCK] != 0
        {
            return Ok(());
        }
        let amount_to_give = amount * dec!(0.5);
        if amount_to_give < Dec::ONE {
            return Ok(());
        }
        // MP: `GetTeammatesOf(Owner).Where(c => c.IsAlive && c.IsPlayer && c.Player.Creature != Owner)`
        // LAZY: the `Where` is enumerated by the `foreach`; nothing changes the team in between.
        let enumerable: Vec<CreatureId> =
            cx.teammates_of(me.owner).into_iter().filter(|&c| cx.is_alive(c) && cx.creature(c).is_player && c != me.owner).collect();
        cx.power_mut(me).data[HAS_ALREADY_BEEN_GIVEN_BLOCK] = 1;
        for item in enumerable {
            CreatureCmd::gain_block(cx, item, amount_to_give, ValueProp::UNPOWERED, None)?;
        }
        cx.power_mut(me).data[HAS_ALREADY_BEEN_GIVEN_BLOCK] = 0;
        Ok(())
    }
}}

impl PowerBehavior for BeaconOfHopePower {}
