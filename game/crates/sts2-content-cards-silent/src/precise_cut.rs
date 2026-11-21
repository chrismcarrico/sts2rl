// PORT-STATUS: done
//! `PreciseCut` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/PreciseCut.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class PreciseCut : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(13m),
//         new ExtraDamageVar(2m),
//         new CalculatedDamageVar(ValueProp.Move).WithMultiplier((CardModel card, Creature? _) =>
//         {
//             int num = PileType.Hand.GetPile(card.Owner).Cards.Count;
//             CardPile? pile = card.Pile;
//             if (pile != null && pile.Type == PileType.Hand)
//             {
//                 num--;
//             }
//             return -num;
//         })
//     });
//     public PreciseCut()
//         : base(0, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.CalculatedDamage).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash", null, "dagger_throw.mp3")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.CalculationBase.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PreciseCut;

impl Hooks<CardUid> for PreciseCut {}

impl CardBehavior for PreciseCut {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack_calculated(me, Var::CalculatedDamage).from_card(me).targeting(cx.g, target).execute(cx)?;
        Ok(())
    }

    /// Minus the number of *other* cards in hand.
    fn calc_multiplier(&self, g: &Game, me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        let mut num = g.combat().pcs[0].hand.len() as i32;
        if g.card(me).pile == PileType::Hand {
            num -= 1;
        }
        Dec::from_i32(-num)
    }

}
