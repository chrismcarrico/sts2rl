// PORT-STATUS: done
//! `FoulPotion` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/FoulPotion.cs`
//
// Other overrides: Rarity, Usage, TargetType, PassesCustomUsabilityCheck, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class FoulPotion : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Event;
//     public override PotionUsage Usage => PotionUsage.AnyTime;
//     public override TargetType TargetType
//     {
//         get
//         {
//             if (!CombatManager.Instance.IsInProgress)
//             {
//                 return TargetType.TargetedNoCreature;
//             }
//             return TargetType.AllEnemies;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(12m, ValueProp.Unpowered),
//         new GoldVar(100)
//     });
//     public override bool PassesCustomUsabilityCheck
//     {
//         get
//         {
//             if (CombatManager.Instance.IsInProgress)
//             {
//                 return true;
//             }
//             if (Owner.RunState.CurrentRoom is MerchantRoom)
//             {
//                 return GetFoulPotionMerchantTarget(Owner.RunState.CurrentRoom).button != null;
//             }
//             if (Owner.RunState.CurrentRoom is EventRoom eventRoom && eventRoom.CanonicalEvent is FakeMerchant)
//             {
//                 return GetFoulPotionMerchantTarget(Owner.RunState.CurrentRoom).button != null;
//             }
//             return false;
//         }
//     }
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         if (CombatManager.Instance.IsInProgress)
//         {
//             Creature creature = Owner.Creature;
//             DamageVar damage = DynamicVars.Damage;
//             await CreatureCmd.Damage(choiceContext, Owner.Creature.CombatState.Creatures.Where((Creature c) => !c.IsPet), damage.BaseValue, damage.Props, creature, null);
//         }
//         else if (Owner.RunState.CurrentRoom is MerchantRoom)
//         {
//             NMerchantRoom nMerchantRoom = NRun.Instance?.MerchantRoom;
//             if (nMerchantRoom != null)
//             {
//                 ShowPotionVfx(nMerchantRoom.MerchantButton);
//                 nMerchantRoom.FoulPotionThrown(this);
//             }
//             await PlayerCmd.GainGold(DynamicVars.Gold.BaseValue, Owner);
//         }
//         else
//         {
//             if (!(Owner.RunState.CurrentRoom is EventRoom eventRoom) || !(eventRoom.CanonicalEvent is FakeMerchant))
//             {
//                 return;
//             }
//             EventModel localMutableEvent = eventRoom.LocalMutableEvent;
//             if (localMutableEvent == null || !(localMutableEvent.Node is NFakeMerchant nFakeMerchant))
//             {
//                 return;
//             }
//             ShowPotionVfx(nFakeMerchant.MerchantButton);
//             List<Task> list = new List<Task>();
//             foreach (Player player in Owner.RunState.Players)
//             {
//                 FakeMerchant fakeMerchant = (FakeMerchant)RunManager.Instance.EventSynchronizer.GetEventForPlayer(player);
//                 list.Add(fakeMerchant.FoulPotionThrown(this));
//             }
//             await Task.WhenAll(list);
//         }
//     }
//     private void ShowPotionVfx(NMerchantButton? merchantButton)
//     {
//         if (!TestMode.IsOn && merchantButton != null)
//         {
//             string scenePath = SceneHelper.GetScenePath("vfx/vfx_slime_impact");
//             Node2D node2D = PreloadManager.Cache.GetScene(scenePath).Instantiate<Node2D>(PackedScene.GenEditState.Disabled);
//             merchantButton.GetParent().AddChildSafely(node2D);
//             node2D.GlobalPosition = merchantButton.GlobalPosition;
//         }
//     }
//     public static (NMerchantButton? button, Control? screenContext) GetFoulPotionMerchantTarget(AbstractRoom room)
//     {
//         if (room.RoomType == RoomType.Shop)
//         {
//             NMerchantRoom instance = NMerchantRoom.Instance;
//             if (instance != null)
//             {
//                 NMerchantInventory inventory = instance.Inventory;
//                 if (inventory != null && !inventory.IsOpen)
//                 {
//                     return (button: instance.MerchantButton, screenContext: instance);
//                 }
//             }
//         }
//         if (room is EventRoom eventRoom && eventRoom.CanonicalEvent is FakeMerchant)
//         {
//             EventModel localMutableEvent = eventRoom.LocalMutableEvent;
//             if (localMutableEvent != null && localMutableEvent.Node is NFakeMerchant nFakeMerchant)
//             {
//                 NMerchantInventory inventory = nFakeMerchant.Inventory;
//                 if (inventory != null && !inventory.IsOpen)
//                 {
//                     return (button: nFakeMerchant.MerchantButton, screenContext: nFakeMerchant);
//                 }
//             }
//         }
//         return (button: null, screenContext: null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_misc::*;

pub struct FoulPotion;

// DROPPED: ShowPotionVfx, GetFoulPotionMerchantTarget: they only locate UI nodes. The one gameplay fact they
// carry ("the merchant's inventory screen is not open") has no counterpart in the engine's shop flow, so the
// usability check below reduces to "the current room is a merchant / the FakeMerchant event".

/// `Owner.RunState.CurrentRoom is MerchantRoom`
fn in_merchant_room(g: &Game) -> bool {
    g.in_run() && !g.in_combat() && g.run().room_type == RoomType::Shop && g.run().event.is_none()
}

/// `Owner.RunState.CurrentRoom is EventRoom eventRoom && eventRoom.CanonicalEvent is FakeMerchant`
fn in_fake_merchant_event(g: &Game) -> bool {
    g.in_run() && !g.in_combat() && g.run().event.as_ref().is_some_and(|e| e.id == EventId::FakeMerchant)
}

impl Hooks<PotionRef> for FoulPotion {}

impl PotionBehavior for FoulPotion {
    fn target_type(&self, g: &Game, _id: PotionId) -> TargetType {
        if !hook::in_progress(g) {
            return TargetType::TargetedNoCreature;
        }
        TargetType::AllEnemies
    }

    fn passes_custom_usability_check(&self, g: &Game, _me: PotionRef) -> bool {
        if hook::in_progress(g) {
            return true;
        }
        if in_merchant_room(g) {
            return true;
        }
        if in_fake_merchant_event(g) {
            return true;
        }
        false
    }

    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        if hook::in_progress(cx.g) {
            let creature = cx.owner_creature(_me);
            let (damage, props) = potion_var_with_props(PotionId::FoulPotion, Var::Damage);
            // `CombatState.Creatures.Where(c => !c.IsPet)`: allies then enemies, the player included.
            let targets: Vec<CreatureId> = cx.all_creatures().into_iter().filter(|c| !cx.creature(*c).is_pet).collect();
            CreatureCmd::damage(cx, &targets, damage, props, Some(creature), None)?;
        } else if in_merchant_room(cx.g) {
            PlayerCmd::gain_gold(cx, cx.owner(_me), cx.potion_var(PotionId::FoulPotion, Var::Gold))?;
        } else {
            if !in_fake_merchant_event(cx.g) {
                return Ok(());
            }
            // `FakeMerchant.FoulPotionThrown(this)`: starts the fight with the rug and the stocked relics as rewards.
            // MP-APPROX: `foreach (Player player in Owner.RunState.Players)`: C# notifies every player's
            // FakeMerchant instance; the engine keeps one event for the room, notified once.
            // MP-APPROX: `EventSynchronizer.GetEventForPlayer(player)`: no per-player event instances in the engine.
            event::foul_potion_thrown(cx)?;
        }
        Ok(())
    }

}
