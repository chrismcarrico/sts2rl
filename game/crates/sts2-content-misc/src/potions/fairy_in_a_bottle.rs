// PORT-STATUS: blocked
//! `FairyInABottle` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/FairyInABottle.cs`
//
// Hooks overridden in C#: ShouldDie, AfterPreventingDeath
// Other overrides: Rarity, Usage, TargetType, CanBeGeneratedInCombat, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class FairyInABottle : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.Automatic;
//     public override TargetType TargetType => TargetType.Self;
//     public override bool CanBeGeneratedInCombat => false;
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         await CreatureCmd.Heal(target, Math.Max((decimal)target.MaxHp * 0.3m, 1m));
//     }
//     public override bool ShouldDie(Creature creature)
//     {
//         if (creature != Owner.Creature)
//         {
//             return true;
//         }
//         return false;
//     }
//     public override async Task AfterPreventingDeath(Creature creature)
//     {
//         await OnUseWrapper(new ThrowingPlayerChoiceContext(), creature);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FairyInABottle;

/// `OnUse`
fn on_use(cx: &mut Cx, target: Option<CreatureId>) -> R {
    // PotionModel.AssertValidForTargetedPotion(target)
    let target = target.expect("target");
    let amount = (Dec::from_i32(cx.creature(target).max_hp) * dec!(0.3)).max(Dec::ONE);
    CreatureCmd::heal(cx, target, amount)
}

hooks! { impl Hooks<PotionRef> for FairyInABottle {
    fn should_die(&self, g: &Game, _me: PotionRef, creature: CreatureId) -> bool {
        if creature != g.player_creature() {
            return true;
        }
        false
    }

    fn after_preventing_death(&self, cx: &mut Cx, me: PotionRef, creature: CreatureId) -> R {
        // BLOCKED(core): potion-on-use-wrapper
        // `await OnUseWrapper(new ThrowingPlayerChoiceContext(), creature)`: the engine only exposes the
        // wrapper through `PotionCmd::use_potion_action`, which is the *action* (it re-validates the target,
        // which is dead here, and runs the executor's win check). Until `PotionModel.OnUseWrapper` is callable
        // for a held potion, its steps are spelled out here in C# order.
        let Some(slot) = cx.player.potions.iter().position(|p| p.as_ref().is_some_and(|p| p.uid == me)) else {
            return Ok(());
        };
        let id = PotionId::FairyInABottle;
        let target = Some(creature);
        // RemoveBeforeUse()
        cx.player.potions[slot] = None;
        let in_combat = cx.in_combat();
        hook::before_potion_used(cx, me, id, target)?;
        if in_combat {
            combat::begin_card_or_potion_effect(cx.g);
        }
        let r = on_use(cx, target);
        if cx.in_combat() {
            combat::end_card_or_potion_effect(cx.g);
        }
        r?;
        if in_combat && hook::in_progress(cx.g) {
            cx.history_add(Some(CreatureId::PLAYER), HistoryKind::PotionUsed { potion: id, target });
        }
        hook::after_potion_used(cx, me, id, target)?;
        if cx.in_combat() {
            combat::check_for_empty_hand(cx)?;
        }
        Ok(())
    }
}}

impl PotionBehavior for FairyInABottle {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        on_use(cx, target)
    }

    fn ported(&self) -> bool {
        false
    }
}
