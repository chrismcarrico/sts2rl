// PORT-STATUS: stub
//! `SkittishPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SkittishPower.cs`
//
// Hooks overridden in C#: AfterAttack, AfterSideTurnEnd
// Other overrides: Type, StackType, ShouldScaleInMultiplayer, InitInternalData, GetScaledAmountForMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SkittishPower : PowerModel
// {
//     private class Data
//     {
//         public bool hasGainedBlockThisTurn;
//     }
//     private const string _extendSfx = "event:/sfx/enemy/enemy_attacks/phantasmal_gardeners/phantasmal_gardeners_extend";
//     private const string _retractSfx = "event:/sfx/enemy/enemy_attacks/phantasmal_gardeners/phantasmal_gardeners_retract";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool ShouldScaleInMultiplayer => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public bool HasGainedBlockThisTurn
//     {
//         get
//         {
//             return GetInternalData<Data>().hasGainedBlockThisTurn;
//         }
//         private set
//         {
//             AssertMutable();
//             GetInternalData<Data>().hasGainedBlockThisTurn = value;
//         }
//     }
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override async Task AfterAttack(PlayerChoiceContext choiceContext, AttackCommand command)
//     {
//         if (!HasGainedBlockThisTurn && command.DamageProps.HasFlag(ValueProp.Move) && command.ModelSource is CardModel)
//         {
//             DamageResult damageResult = command.Results.SelectMany((List<DamageResult> r) => r).FirstOrDefault((DamageResult r) => r.Receiver == Owner);
//             if (damageResult != null && damageResult.UnblockedDamage != 0)
//             {
//                 HasGainedBlockThisTurn = true;
//                 SfxCmd.Play("event:/sfx/enemy/enemy_attacks/phantasmal_gardeners/phantasmal_gardeners_retract");
//                 await CreatureCmd.TriggerAnim(Owner, "BlockStart", 0.3f);
//                 await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//             }
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side != Owner.Side)
//         {
//             if (HasGainedBlockThisTurn)
//             {
//                 SfxCmd.Play("event:/sfx/enemy/enemy_attacks/phantasmal_gardeners/phantasmal_gardeners_extend");
//                 await CreatureCmd.TriggerAnim(Owner, "BlockEnd", 0.15f);
//             }
//             HasGainedBlockThisTurn = false;
//         }
//     }
//     public override decimal GetScaledAmountForMultiplayer(ICombatState combatState, Creature? applier, decimal amount, Creature target, CardModel? cardSource)
//     {
//         return amount * (1m + (decimal)(combatState.Players.Count - 1) * 0.5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SkittishPower;

impl Hooks<PowerRef> for SkittishPower {}

impl PowerBehavior for SkittishPower {
    fn ported(&self) -> bool {
        false
    }
}
