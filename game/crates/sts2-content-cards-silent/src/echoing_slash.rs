// PORT-STATUS: done
//! `EchoingSlash` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/EchoingSlash.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class EchoingSlash : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(10m, ValueProp.Move));
//     public EchoingSlash()
//         : base(1, CardType.Attack, CardRarity.Rare, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await using AttackContext attackContext = await AttackCommand.CreateContextAsync(CombatState, choiceContext, this);
//         int attackCount = 1;
//         while (attackCount > 0)
//         {
//             attackCount--;
//             IEnumerable<DamageResult> enumerable = await CreatureCmd.Damage(choiceContext, CombatState.HittableEnemies, DynamicVars.Damage, Owner.Creature, this);
//             attackContext.AddHit(enumerable);
//             attackCount += enumerable.Count((DamageResult r) => r.WasTargetKilled);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EchoingSlash;

impl Hooks<CardUid> for EchoingSlash {}

impl CardBehavior for EchoingSlash {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let mut attack_context = DamageCmd::create_context(cx, me)?;
        let mut attack_count = 1;
        while attack_count > 0 {
            attack_count -= 1;
            let enemies = cx.hittable_enemies();
            let (amount, props) = {
                let c = cx.card(me);
                (c.var(Var::Damage), c.var_def(Var::Damage).props)
            };
            let results = CreatureCmd::damage(cx, &enemies, amount, props, Some(cx.owner_creature(me)), Some(me))?;
            attack_count += results.iter().filter(|r| r.was_target_killed).count() as i32;
            attack_context.add_hit(results);
        }
        // `await using` disposal
        DamageCmd::dispose_context(cx, attack_context)?;

        Ok(())
    }
}
