// PORT-STATUS: done
//! `GoldAxe` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/GoldAxe.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class GoldAxe : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(0m),
//         new ExtraDamageVar(1m),
//         new CalculatedDamageVar(ValueProp.Move).WithMultiplier((CardModel _, Creature? _) => CombatManager.Instance.History.CardPlaysFinished.Count())
//     });
//     public GoldAxe()
//         : base(1, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.CalculatedDamage).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_dramatic_stab", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Retain);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GoldAxe;

impl Hooks<CardUid> for GoldAxe {}

impl CardBehavior for GoldAxe {
    fn calc_multiplier(&self, g: &Game, _me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        Dec::from_i32(g.card_plays_finished().count() as i32)
    }
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack_calculated(me, Var::CalculatedDamage).from_card(me).targeting(cx.g, target).execute(cx)?;
        Ok(())
    }
}
