// PORT-STATUS: done
//! `Radiate` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Radiate.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Radiate : CardModel
// {
//     private const string _calculatedHitsKey = "CalculatedHits";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[5]
//     {
//         new DamageVar(3m, ValueProp.Move),
//         new StarsVar(1),
//         new CalculationBaseVar(0m),
//         new CalculationExtraVar(1m),
//         new CalculatedVar("CalculatedHits").WithMultiplier((CardModel card, Creature? _) => (from e in CombatManager.Instance.History.Entries.OfType<StarsModifiedEntry>()
//             where e.HappenedThisTurn(card.CombatState) && e.Amount > 0 && e.Actor == card.Owner.Creature
//             select e).Sum((StarsModifiedEntry e) => e.Amount))
//     });
//     public Radiate()
//         : base(0, CardType.Attack, CardRarity.Uncommon, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount((int)((CalculatedVar)DynamicVars["CalculatedHits"]).Calculate(cardPlay.Target)).FromCard(this)
//             .TargetingAllOpponents(CombatState)
//             .WithHitFx("vfx/vfx_starry_impact", null, "slash_attack.mp3")
//             .SpawningHitVfxOnEachCreature()
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Radiate;

impl Hooks<CardUid> for Radiate {}

impl CardBehavior for Radiate {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let hits = vars::calculate_int(cx.g, me, Var::CalculatedHits, play.target);
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(hits).from_card(me).targeting_all_opponents(cx.g).execute(cx)?;
        Ok(())
    }
    fn calc_multiplier(&self, g: &Game, _me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        let mut sum = 0;
        for e in g.history() {
            if let HistoryKind::StarsModified { amount } = e.kind {
                if e.happened_this_turn(g) && amount > 0 && e.actor == Some(g.owner_creature(_me)) {
                    sum += amount;
                }
            }
        }
        Dec::from_i32(sum)
    }
}
