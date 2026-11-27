// PORT-STATUS: done
//! `Resonance` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Resonance.cs`
//
// Other overrides: CanonicalStarCost, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Resonance : CardModel
// {
//     public override int CanonicalStarCost => 3;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<StrengthPower>(1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public Resonance()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         int intValue = DynamicVars["StrengthPower"].IntValue;
//         await PowerCmd.Apply<StrengthPower>(choiceContext, Owner.Creature, intValue, Owner.Creature, this);
//         foreach (Creature hittableEnemy in CombatState.HittableEnemies)
//         {
//             await PowerCmd.Apply<StrengthPower>(choiceContext, hittableEnemy, -1m, Owner.Creature, this);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["StrengthPower"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::cmd::power::apply_self;

pub struct Resonance;

impl Hooks<CardUid> for Resonance {}

impl CardBehavior for Resonance {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let int_value = cx.card(me).var_int(Var::StrengthPower);
        apply_self(cx, me, PowerId::StrengthPower, Dec::from_i32(int_value))?;
        for hittable_enemy in cx.hittable_enemies() {
            PowerCmd::apply(cx, PowerId::StrengthPower, hittable_enemy, Dec::from_i32(-1), Some(cx.owner_creature(me)), Some(me))?;
        }
        Ok(())
    }
}
