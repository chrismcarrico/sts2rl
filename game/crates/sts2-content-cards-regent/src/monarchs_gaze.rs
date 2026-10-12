// PORT-STATUS: done
//! `MonarchsGaze` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/MonarchsGaze.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class MonarchsGaze : CardModel
// {
//     private const string _strengthLossKey = "StrengthLoss";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("StrengthLoss", 1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public MonarchsGaze()
//         : base(2, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<MonarchsGazePower>(choiceContext, Owner.Creature, DynamicVars["StrengthLoss"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::cmd::power::apply_self;

pub struct MonarchsGaze;

impl Hooks<CardUid> for MonarchsGaze {}

impl CardBehavior for MonarchsGaze {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        apply_self(cx, me, PowerId::MonarchsGazePower, cx.card(me).var(Var::StrengthLoss))?;
        Ok(())
    }
}
