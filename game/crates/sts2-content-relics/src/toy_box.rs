// PORT-STATUS: blocked
//! `ToyBox` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ToyBox.cs`
//
// Hooks overridden in C#: AfterCombatEnd
// Other overrides: Rarity, HasUponPickupEffect, IsUsedUp, ShowCounter, DisplayAmount, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ToyBox : RelicModel
// {
//     private const string _relicsKey = "Relics";
//     private const string _combatsKey = "Combats";
//     private bool _isActivating;
//     private int _combatsSeen;
//     public static LocString WaxRelicPrefix => new LocString("relics", "TOY_BOX.waxRelicPrefix");
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     public override bool IsUsedUp => CombatsSeen >= DynamicVars["Combats"].IntValue * DynamicVars["Relics"].IntValue;
//     public override bool ShowCounter => !IsUsedUp;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsActivating)
//             {
//                 return CombatsSeen % DynamicVars["Combats"].IntValue;
//             }
//             return DynamicVars["Combats"].IntValue;
//         }
//     }
//     private bool IsActivating
//     {
//         get
//         {
//             return _isActivating;
//         }
//         set
//         {
//             AssertMutable();
//             _isActivating = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     [SavedProperty]
//     public int CombatsSeen
//     {
//         get
//         {
//             return _combatsSeen;
//         }
//         set
//         {
//             AssertMutable();
//             _combatsSeen = value;
//             InvokeDisplayAmountChanged();
//             if (IsUsedUp)
//             {
//                 Status = RelicStatus.Disabled;
//             }
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("Relics", 4m),
//         new DynamicVar("Combats", 3m)
//     });
//     public override async Task AfterObtained()
//     {
//         List<Reward> list = new List<Reward>();
//         for (int i = 0; i < DynamicVars["Relics"].IntValue; i++)
//         {
//             RelicModel relicModel = RelicFactory.PullNextRelicFromFront(Owner).ToMutable();
//             relicModel.IsWax = true;
//             list.Add(new RelicReward(relicModel, Owner));
//         }
//         await RewardsCmd.OfferCustom(Owner, list);
//     }
//     public override async Task AfterCombatEnd(CombatRoom __)
//     {
//         CombatsSeen++;
//         if (CombatsSeen % DynamicVars["Combats"].IntValue == 0)
//         {
//             TaskHelper.RunSafely(DoActivateVisuals());
//             RelicModel relicModel = Owner.Relics.FirstOrDefault((RelicModel r) => r != null && r.IsWax && !r.IsMelted);
//             if (relicModel != null)
//             {
//                 await RelicCmd.Melt(relicModel);
//                 await Cmd.CustomScaledWait(0.5f, 0.75f);
//             }
//         }
//     }
//     private async Task DoActivateVisuals()
//     {
//         IsActivating = true;
//         Flash();
//         await Cmd.Wait(1f);
//         IsActivating = false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ToyBox;

/// `CombatsSeen` (`[SavedProperty]`)
const COMBATS_SEEN: usize = 0;

// DROPPED: `IsActivating` / `DoActivateVisuals` (counter display only).

hooks! { impl Hooks<RelicRef> for ToyBox {
    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).unwrap().state[COMBATS_SEEN] += 1;
        let combats = cx.relic_var(RelicId::ToyBox, Var::Combats).trunc_i32();
        if cx.relic(me).unwrap().state[COMBATS_SEEN] % combats == 0 {
            let relic_model = cx.player.relics.iter().find(|r| r.is_wax && !r.is_melted).map(|r| r.uid);
            if let Some(r) = relic_model {
                RelicCmd::melt(cx, r)?;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for ToyBox {
    fn ported(&self) -> bool {
        false
    }
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let mut list: Vec<Reward> = Vec::new();
        for _ in 0..cx.relic_var(RelicId::ToyBox, Var::Relics).trunc_i32() {
            let relic_model = relic_bag::pull_next_relic_from_front(cx.g);
            // BLOCKED(core): wax-relic-reward. C#: `relicModel.IsWax = true; list.Add(new RelicReward(relicModel, Owner))`;
            // `Reward::Relic` cannot carry the wax flag, so these relics are obtained as ordinary (never melting) relics.
            list.push(Reward::relic(relic_model));
        }
        rewards::offer_custom(cx, list)
    }
    fn is_used_up(&self, g: &Game, me: RelicRef) -> bool {
        g.relic(me).unwrap().state[COMBATS_SEEN] >= g.relic_var(RelicId::ToyBox, Var::Combats).trunc_i32() * g.relic_var(RelicId::ToyBox, Var::Relics).trunc_i32()
    }
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        if self.is_used_up(g, me) {
            return None;
        }
        Some(g.relic(me).unwrap().state[COMBATS_SEEN] % g.relic_var(RelicId::ToyBox, Var::Combats).trunc_i32())
    }
}
