// PORT-STATUS: done
//! `BouncingFlask` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BouncingFlask.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BouncingFlask : CardModel
// {
//     private readonly Color _vfxTint = new Color("83eb85");
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<PoisonPower>(3m),
//         new RepeatVar(3)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     public BouncingFlask()
//         : base(2, CardType.Skill, CardRarity.Uncommon, TargetType.RandomEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         Vector2 lastPos = Vector2.Zero;
//         for (int i = 0; i < DynamicVars.Repeat.IntValue; i++)
//         {
//             Creature enemy = Owner.RunState.Rng.CombatTargets.NextItem(CombatState.HittableEnemies);
//             if (enemy == null)
//             {
//                 continue;
//             }
//             if (TestMode.IsOff)
//             {
//                 if (i == 0)
//                 {
//                     lastPos = NCombatRoom.Instance.GetCreatureNode(Owner.Creature).VfxSpawnPosition;
//                 }
//                 NCreature targetNode = NCombatRoom.Instance.GetCreatureNode(enemy);
//                 if (targetNode != null)
//                 {
//                     NItemThrowVfx child = NItemThrowVfx.Create(lastPos, targetNode.GetBottomOfHitbox(), ModelDb.Potion<PoisonPotion>().Image);
//                     NCombatRoom.Instance.CombatVfxContainer.AddChildSafely(child);
//                     lastPos = targetNode.VfxSpawnPosition;
//                     await Cmd.Wait(0.5f);
//                     NSplashVfx child2 = NSplashVfx.Create(targetNode.VfxSpawnPosition, _vfxTint);
//                     NCombatRoom.Instance.CombatVfxContainer.AddChildSafely(child2);
//                     NLiquidOverlayVfx child3 = NLiquidOverlayVfx.Create(enemy, _vfxTint);
//                     NCombatRoom.Instance.CombatVfxContainer.AddChildSafely(child3);
//                     NGaseousImpactVfx child4 = NGaseousImpactVfx.Create(targetNode.VfxSpawnPosition, _vfxTint);
//                     NCombatRoom.Instance.CombatVfxContainer.AddChildSafely(child4);
//                 }
//             }
//             await PowerCmd.Apply<PoisonPower>(choiceContext, enemy, DynamicVars.Poison.BaseValue, Owner.Creature, this);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Repeat.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BouncingFlask;

impl Hooks<CardUid> for BouncingFlask {}

impl CardBehavior for BouncingFlask {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        for _ in 0..cx.card(me).var_int(Var::Repeat) {
            let enemies = cx.hittable_enemies();
            let Some(enemy) = cx.rng(Stream::CombatTargets).next_item(&enemies) else { continue };
            PowerCmd::apply(cx, PowerId::PoisonPower, enemy, cx.card(me).var(Var::PoisonPower), Some(cx.owner_creature(me)), Some(me))?;
        }

        Ok(())
    }
}
