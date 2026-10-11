// PORT-STATUS: stub
//! `CurlUpPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CurlUpPower.cs`
//
// Hooks overridden in C#: AfterDamageReceived, AfterCardPlayed
// Other overrides: Type, StackType, ShouldScaleInMultiplayer, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CurlUpPower : PowerModel
// {
//     private class Data
//     {
//         public CardModel? playedCard;
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool ShouldScaleInMultiplayer => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult _, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return Task.CompletedTask;
//         }
//         if (cardSource == null)
//         {
//             return Task.CompletedTask;
//         }
//         if (GetInternalData<Data>().playedCard != null && cardSource != GetInternalData<Data>().playedCard)
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().playedCard = cardSource;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card == GetInternalData<Data>().playedCard)
//         {
//             GetInternalData<Data>().playedCard = null;
//             SfxCmd.Play("event:/sfx/enemy/enemy_attacks/giant_louse/giant_louse_curl");
//             await CreatureCmd.TriggerAnim(Owner, "Curl", 0.25f);
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//             if (Owner.Monster is LouseProgenitor louseProgenitor)
//             {
//                 louseProgenitor.Curled = true;
//             }
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CurlUpPower;

impl Hooks<PowerRef> for CurlUpPower {}

impl PowerBehavior for CurlUpPower {
    fn ported(&self) -> bool {
        false
    }
}
