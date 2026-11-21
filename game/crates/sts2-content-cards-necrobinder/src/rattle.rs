// PORT-STATUS: done
//! `Rattle` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Rattle.cs`
//
// Other overrides: ShouldGlowRedInternal, CanonicalTags, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Rattle : CardModel
// {
//     private const string _calculatedHitsKey = "CalculatedHits";
//     protected override bool ShouldGlowRedInternal => Owner.IsOstyMissing;
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.OstyAttack };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[4]
//     {
//         new OstyDamageVar(7m, ValueProp.Move),
//         new CalculationBaseVar(0m),
//         new CalculationExtraVar(1m),
//         new CalculatedVar("CalculatedHits").WithMultiplier((CardModel card, Creature? _) => 1 + CombatManager.Instance.History.Entries.OfType<CreatureAttackedEntry>().Count((CreatureAttackedEntry e) => e.Actor == card.Owner.Osty && e.HappenedThisTurn(card.CombatState)))
//     });
//     public Rattle()
//         : base(1, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         if (!Osty.CheckMissingWithAnim(Owner))
//         {
//             await DamageCmd.Attack(DynamicVars.OstyDamage.BaseValue).FromOsty(Owner.Osty, this).Targeting(cardPlay.Target)
//                 .WithHitCount((int)((CalculatedVar)DynamicVars["CalculatedHits"]).Calculate(cardPlay.Target))
//                 .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//                 .Execute(choiceContext);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.OstyDamage.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Rattle;

impl Hooks<CardUid> for Rattle {}

impl CardBehavior for Rattle {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        if cx.is_osty_alive_of(cx.owner(me)) {
            let osty = cx.osty_of(cx.owner(me)).expect("Owner.Osty");
            let hits = vars::calculate_int(cx.g, me, Var::CalculatedHits, Some(target));
            DamageCmd::attack(cx.card(me).var(Var::OstyDamage)).from_osty(osty, me).targeting(cx.g, target).with_hit_count(hits).execute(cx)?;
        }
        Ok(())
    }

    fn calc_multiplier(&self, g: &Game, _me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        let osty = g.osty_of(g.owner(_me));
        let n = g.history().iter().filter(|e| matches!(e.kind, HistoryKind::CreatureAttacked { .. }) && e.actor == osty && e.happened_this_turn(g)).count();
        Dec::from_i32(1 + n as i32)
    }
}
