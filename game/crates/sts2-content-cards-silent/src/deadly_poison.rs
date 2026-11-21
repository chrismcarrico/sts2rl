// PORT-STATUS: done
//! `DeadlyPoison` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/DeadlyPoison.cs`
//
// Other overrides: ExtraRunAssetPaths, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class DeadlyPoison : CardModel
// {
//     protected override IEnumerable<string> ExtraRunAssetPaths => NSmokePuffVfx.AssetPaths;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<PoisonPower>(5m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     public DeadlyPoison()
//         : base(1, CardType.Skill, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         NPoisonImpactVfx child = NPoisonImpactVfx.Create(cardPlay.Target);
//         NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(child);
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await PowerCmd.Apply<PoisonPower>(choiceContext, cardPlay.Target, DynamicVars.Poison.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Poison.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DeadlyPoison;

impl Hooks<CardUid> for DeadlyPoison {}

impl CardBehavior for DeadlyPoison {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        PowerCmd::apply(cx, PowerId::PoisonPower, target, cx.card(me).var(Var::PoisonPower), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
