// PORT-STATUS: done
//! `RavenousPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/RavenousPower.cs`
//
// Hooks overridden in C#: AfterDeath
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class RavenousPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<StrengthPower>(),
//         HoverTipFactory.Static(StaticHoverTip.Stun)
//     });
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature target, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (!wasRemovalPrevented && target != Owner && target.Side == Owner.Side && !Owner.IsDead)
//         {
//             Flash();
//             SfxCmd.Play("event:/sfx/enemy/enemy_attacks/corpse_slugs/corpse_slugs_ravenous");
//             await CreatureCmd.TriggerAnim(Owner, "DevourStartTrigger", 0.5f);
//             ((CorpseSlug)Owner.Monster).IsRavenous = true;
//             await CreatureCmd.Stun(Owner, StunnedMove);
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, Amount, Owner, null);
//         }
//     }
//     private async Task StunnedMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/corpse_slugs/corpse_slugs_ravenous_up_double");
//         await CreatureCmd.TriggerAnim(Owner, "DevourEndkTrigger", 0.5f);
//         ((CorpseSlug)Owner.Monster).IsRavenous = false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RavenousPower;

/// `CorpseSlug.IsRavenous` (the slug's `IS_RAVENOUS` slot; only its animator reads it).
const SLUG_IS_RAVENOUS: usize = 2;

/// Name under which `StunnedMove` is registered (see `helpers_monsters_underdocks::register`).
pub const STUNNED_MOVE: &str = "RavenousPower.StunnedMove";

hooks! { impl Hooks<PowerRef> for RavenousPower {
    fn after_death(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, was_removal_prevented: bool) -> R {
        if !was_removal_prevented && creature != me.owner && cx.creature(creature).side == cx.creature(me.owner).side && !cx.is_dead(me.owner) {
            cx.monster_mut(me.owner).state[SLUG_IS_RAVENOUS] = 1;
            // `CreatureCmd.Stun(Owner, StunnedMove)`
            monster::stun_internal_with(cx.g, me.owner, Some(STUNNED_MOVE), None);
            let amount = Dec::from_i32(cx.power(me).amount);
            PowerCmd::apply(cx, PowerId::StrengthPower, me.owner, amount, Some(me.owner), None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for RavenousPower {}

/// `StunnedMove(targets)`; `me` is the power's owner.
pub fn stunned_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    cx.monster_mut(me).state[SLUG_IS_RAVENOUS] = 0;
    Ok(())
}
