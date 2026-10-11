// PORT-STATUS: done
//! `Exterminate` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Exterminate.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Exterminate : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(3m, ValueProp.Move),
//         new RepeatVar(4)
//     });
//     public Exterminate()
//         : base(1, CardType.Attack, CardRarity.Event, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(DynamicVars.Repeat.IntValue).FromCard(this)
//             .TargetingAllOpponents(CombatState)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Exterminate;

impl Hooks<CardUid> for Exterminate {}

impl CardBehavior for Exterminate {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let (damage, repeat) = {
            let c = cx.card(me);
            (c.var(Var::Damage), c.var_int(Var::Repeat))
        };
        DamageCmd::attack(damage).with_hit_count(repeat).from_card(me).targeting_all_opponents(cx.g).execute(cx)?;
        Ok(())
    }
}
