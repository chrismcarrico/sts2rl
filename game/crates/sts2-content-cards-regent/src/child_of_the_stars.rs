// PORT-STATUS: done
//! `ChildOfTheStars` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/ChildOfTheStars.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class ChildOfTheStars : CardModel
// {
//     private const string _blockForStarsKey = "BlockForStars";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("BlockForStars", 2m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public ChildOfTheStars()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<ChildOfTheStarsPower>(choiceContext, Owner.Creature, DynamicVars["BlockForStars"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["BlockForStars"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::cmd::power::apply_self;

pub struct ChildOfTheStars;

impl Hooks<CardUid> for ChildOfTheStars {}

impl CardBehavior for ChildOfTheStars {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        apply_self(cx, me, PowerId::ChildOfTheStarsPower, cx.card(me).var(Var::BlockForStars))?;
        Ok(())
    }
}
