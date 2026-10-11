// PORT-STATUS: done
//! `PlowPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PlowPower.cs`
//
// Hooks overridden in C#: AfterDamageReceived
// Other overrides: Type, StackType, ShouldScaleInMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PlowPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Stun),
//         HoverTipFactory.FromPower<StrengthPower>()
//     });
//     public override bool ShouldScaleInMultiplayer => true;
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner || result.UnblockedDamage <= 0 || target.CurrentHp > Amount)
//         {
//             return;
//         }
//         Flash();
//         List<TemporaryStrengthPower> list = Owner.GetPowerInstances<TemporaryStrengthPower>().ToList();
//         foreach (TemporaryStrengthPower item in list)
//         {
//             await PowerCmd.Remove(item);
//         }
//         await PowerCmd.Remove<StrengthPower>(Owner);
//         MonsterModel monster = Owner.Monster;
//         if (monster is CeremonialBeast ceremonialBeast)
//         {
//             await ceremonialBeast.SetStunned();
//             await CreatureCmd.Stun(Owner, ceremonialBeast.StunnedMove, ceremonialBeast.BeastCryState.StateId);
//         }
//         else
//         {
//             await CreatureCmd.Stun(Owner);
//         }
//         await PowerCmd.Remove(this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PlowPower;

/// `CeremonialBeast.IsInSecondPhase`: monster state slot written by `CeremonialBeast.SetStunned()`
/// (`ceremonial_beast::IS_IN_SECOND_PHASE` in the monsters crate).
const CEREMONIAL_BEAST_IS_IN_SECOND_PHASE: usize = 0;
/// Registered name of `CeremonialBeast.StunnedMove` (`ceremonial_beast::STUNNED_MOVE`).
const CEREMONIAL_BEAST_STUNNED_MOVE: &str = "CeremonialBeast.StunnedMove";
/// `CeremonialBeast.BeastCryState.StateId`
const CEREMONIAL_BEAST_BEAST_CRY_STATE_ID: &str = "BEAST_CRY_MOVE";

hooks! { impl Hooks<PowerRef> for PlowPower {
    fn after_damage_received(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, result: &DamageResult, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if target != me.owner || result.unblocked_damage <= 0 || cx.creature(target).hp > cx.power(me).amount {
            return Ok(());
        }
        // Owner.GetPowerInstances<TemporaryStrengthPower>().ToList()
        let list: Vec<PowerRef> = cx.powers_of(me.owner).filter(|p| cx.power(*p).id.def().base == PowerBase::TemporaryStrength).collect();
        for item in list {
            PowerCmd::remove(cx, item)?;
        }
        PowerCmd::remove_by_id(cx, me.owner, PowerId::StrengthPower)?;
        if cx.creature(me.owner).monster_id() == Some(MonsterId::CeremonialBeast) {
            // ceremonialBeast.SetStunned(): IsStunnedByPlowRemoval (animation only) and IsInSecondPhase.
            cx.monster_mut(me.owner).state[CEREMONIAL_BEAST_IS_IN_SECOND_PHASE] = 1;
            // CreatureCmd.Stun(Owner, ceremonialBeast.StunnedMove, ceremonialBeast.BeastCryState.StateId)
            monster::stun_internal_with(cx.g, me.owner, Some(CEREMONIAL_BEAST_STUNNED_MOVE), Some(CEREMONIAL_BEAST_BEAST_CRY_STATE_ID));
        } else {
            CreatureCmd::stun(cx, me.owner, None)?;
        }
        PowerCmd::remove(cx, me)?;
        Ok(())
    }
}}

// DROPPED: ShouldScaleInMultiplayer: one player.
impl PowerBehavior for PlowPower {}
