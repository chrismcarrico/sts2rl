// PORT-STATUS: done
//! `Conqueror` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Conqueror.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Conqueror : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new ForgeVar(3));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromForge();
//     public Conqueror()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await ForgeCmd.Forge(DynamicVars.Forge.IntValue, Owner, this);
//         await PowerCmd.Apply<ConquerorPower>(choiceContext, cardPlay.Target, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Forge.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::forge_var;

pub struct Conqueror;

impl Hooks<CardUid> for Conqueror {}

impl CardBehavior for Conqueror {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        forge_var(cx, me)?;
        PowerCmd::apply(cx, PowerId::ConquerorPower, target, Dec::ONE, Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
