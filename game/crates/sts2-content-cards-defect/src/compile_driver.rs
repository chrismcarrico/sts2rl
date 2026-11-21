// PORT-STATUS: done
//! `CompileDriver` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/CompileDriver.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class CompileDriver : CardModel
// {
//     private const string _calculatedCardsKey = "CalculatedCards";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[4]
//     {
//         new DamageVar(7m, ValueProp.Move),
//         new CalculationBaseVar(0m),
//         new CalculationExtraVar(1m),
//         new CalculatedVar("CalculatedCards").WithMultiplier((CardModel card, Creature? _) => (from orb in card.Owner.PlayerCombatState.OrbQueue.Orbs
//             group orb by orb.Id).Count())
//     });
//     public CompileDriver()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//         await CardPileCmd.Draw(choiceContext, ((CalculatedVar)DynamicVars["CalculatedCards"]).Calculate(cardPlay.Target), Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CompileDriver;

impl Hooks<CardUid> for CompileDriver {}

impl CardBehavior for CompileDriver {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        let count = vars::calculate(cx.g, me, Var::CalculatedCards, Some(target));
        CardPileCmd::draw(cx, cx.owner(me), count, false)?;
        Ok(())
    }

    fn calc_multiplier(&self, g: &Game, _me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        // `Orbs.GroupBy(orb => orb.Id).Count()`
        let mut kinds: Vec<OrbId> = Vec::new();
        for o in &g.pc(g.owner(_me)).orbs {
            if !kinds.contains(&o.id) {
                kinds.push(o.id);
            }
        }
        Dec::from_i32(kinds.len() as i32)
    }
}
