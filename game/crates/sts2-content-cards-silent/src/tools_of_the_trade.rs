// PORT-STATUS: done
//! `ToolsOfTheTrade` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/ToolsOfTheTrade.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class ToolsOfTheTrade : CardModel
// {
//     public ToolsOfTheTrade()
//         : base(1, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<ToolsOfTheTradePower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ToolsOfTheTrade;

impl Hooks<CardUid> for ToolsOfTheTrade {}

impl CardBehavior for ToolsOfTheTrade {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let p = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::ToolsOfTheTradePower, p, Dec::from_i32(1), Some(p), Some(me))?;
        Ok(())
    }
}
