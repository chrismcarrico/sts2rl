// PORT-STATUS: done
//! `Peck` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Peck.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Peck : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(2m, ValueProp.Move),
//         new RepeatVar(3)
//     });
//     public Peck()
//         : base(1, CardType.Attack, CardRarity.Event, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(DynamicVars.Repeat.IntValue).FromCard(this)
//             .Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Repeat.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Peck;

impl Hooks<CardUid> for Peck {}

impl CardBehavior for Peck {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let (damage, repeat) = {
            let c = cx.card(me);
            (c.var(Var::Damage), c.var_int(Var::Repeat))
        };
        DamageCmd::attack(damage).with_hit_count(repeat).from_card(me).targeting(cx.g, target).execute(cx)?;
        Ok(())
    }
}
