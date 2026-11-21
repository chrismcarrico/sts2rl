// PORT-STATUS: done
//! `FightMe` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/FightMe.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class FightMe : CardModel
// {
//     private const string _enemyStrengthKey = "EnemyStrength";
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[4]
//     {
//         new DamageVar(5m, ValueProp.Move),
//         new RepeatVar(2),
//         new PowerVar<StrengthPower>(3m),
//         new DynamicVar("EnemyStrength", 1m)
//     });
//     public FightMe()
//         : base(2, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(DynamicVars.Repeat.IntValue).FromCard(this)
//             .Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "heavy_attack.mp3")
//             .Execute(choiceContext);
//         await PowerCmd.Apply<StrengthPower>(choiceContext, Owner.Creature, DynamicVars["StrengthPower"].BaseValue, Owner.Creature, this);
//         await PowerCmd.Apply<StrengthPower>(choiceContext, cardPlay.Target, DynamicVars["EnemyStrength"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(1m);
//         DynamicVars.Strength.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FightMe;

impl Hooks<CardUid> for FightMe {}

impl CardBehavior for FightMe {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let hits = cx.card(me).var_int(Var::Repeat);
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(hits).from_card(me).targeting(cx.g, target).execute(cx)?;
        PowerCmd::apply(cx, PowerId::StrengthPower, cx.owner_creature(me), cx.card(me).var(Var::StrengthPower), Some(cx.owner_creature(me)), Some(me))?;
        PowerCmd::apply(cx, PowerId::StrengthPower, target, cx.card(me).var(Var::EnemyStrength), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
