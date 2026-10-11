// PORT-STATUS: done
//! `EndOfDays` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/EndOfDays.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class EndOfDays : CardModel
// {
//     public const int doomAmount = 29;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<DoomPower>(29m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DoomPower>());
//     public EndOfDays()
//         : base(3, CardType.Skill, CardRarity.Rare, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         Vector2? sideCenterFloor = VfxCmd.GetSideCenterFloor(CombatSide.Enemy, CombatState);
//         if (sideCenterFloor.HasValue)
//         {
//             NLargeMagicMissileVfx nLargeMagicMissileVfx = NLargeMagicMissileVfx.Create(sideCenterFloor.Value, new Color("8c2447"));
//             if (nLargeMagicMissileVfx != null)
//             {
//                 NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(nLargeMagicMissileVfx);
//                 await Cmd.Wait(nLargeMagicMissileVfx.WaitTime);
//             }
//         }
//         foreach (Creature hittableEnemy in CombatState.HittableEnemies)
//         {
//             await PowerCmd.Apply<DoomPower>(choiceContext, hittableEnemy, DynamicVars.Doom.BaseValue, Owner.Creature, this);
//         }
//         await DoomPower.DoomKill(DoomPower.GetDoomedCreatures(CombatState.HittableEnemies));
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Doom.UpgradeValueBy(8m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EndOfDays;

impl Hooks<CardUid> for EndOfDays {}

impl CardBehavior for EndOfDays {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        for enemy in cx.hittable_enemies() {
            PowerCmd::apply(cx, PowerId::DoomPower, enemy, cx.card(me).var(Var::DoomPower), Some(cx.player_creature()), Some(me))?;
        }
        let enemies = cx.hittable_enemies();
        let doomed = crate::helpers_necrobinder::get_doomed_creatures(cx.g, &enemies);
        crate::helpers_necrobinder::doom_kill(cx, &doomed)?;
        Ok(())
    }
}
