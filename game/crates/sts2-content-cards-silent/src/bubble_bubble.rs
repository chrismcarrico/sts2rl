// PORT-STATUS: done
//! `BubbleBubble` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BubbleBubble.cs`
//
// Other overrides: ShouldGlowGoldInternal, ExtraRunAssetPaths, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BubbleBubble : CardModel
// {
//     protected override bool ShouldGlowGoldInternal => CombatState?.HittableEnemies.Any((Creature e) => e.HasPower<PoisonPower>()) ?? false;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     protected override IEnumerable<string> ExtraRunAssetPaths => NSmokePuffVfx.AssetPaths;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<PoisonPower>(9m));
//     public BubbleBubble()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         NCreature nCreature = NCombatRoom.Instance?.GetCreatureNode(cardPlay.Target);
//         if (nCreature != null)
//         {
//             NGaseousImpactVfx child = NGaseousImpactVfx.Create(nCreature.VfxSpawnPosition, new Color("83eb85"));
//             NCombatRoom.Instance.CombatVfxContainer.AddChildSafely(child);
//         }
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         if (cardPlay.Target.HasPower<PoisonPower>())
//         {
//             await PowerCmd.Apply<PoisonPower>(choiceContext, cardPlay.Target, DynamicVars.Poison.BaseValue, Owner.Creature, this);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Poison.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BubbleBubble;

impl Hooks<CardUid> for BubbleBubble {}

impl CardBehavior for BubbleBubble {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        if cx.has_power(target, PowerId::PoisonPower) {
            PowerCmd::apply(cx, PowerId::PoisonPower, target, cx.card(me).var(Var::PoisonPower), Some(cx.owner_creature(me)), Some(me))?;
        }
        Ok(())
    }
}
