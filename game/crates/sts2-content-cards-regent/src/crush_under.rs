// PORT-STATUS: done
//! `CrushUnder` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/CrushUnder.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class CrushUnder : CardModel
// {
//     private const string _strengthLossKey = "StrengthLoss";
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(7m, ValueProp.Move),
//         new DynamicVar("StrengthLoss", 1m)
//     });
//     public CrushUnder()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.AttackAnimDelay);
//         IReadOnlyList<Creature> enemies = CombatState.HittableEnemies;
//         foreach (Creature item in enemies)
//         {
//             NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(NSpikeSplashVfx.Create(item));
//         }
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).TargetingAllOpponents(CombatState)
//             .WithHitFx("vfx/vfx_heavy_blunt", null, "blunt_attack.mp3")
//             .WithHitVfxSpawnedAtBase()
//             .Execute(choiceContext);
//         await PowerCmd.Apply<CrushUnderPower>(choiceContext, enemies, DynamicVars["StrengthLoss"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(1m);
//         DynamicVars["StrengthLoss"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CrushUnder;

impl Hooks<CardUid> for CrushUnder {}

impl CardBehavior for CrushUnder {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        // Snapshot taken before the attack (`HittableEnemies` builds a fresh list).
        let enemies = cx.hittable_enemies();
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting_all_opponents(cx.g).execute(cx)?;
        PowerCmd::apply_all(cx, PowerId::CrushUnderPower, &enemies, cx.card(me).var(Var::StrengthLoss), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
