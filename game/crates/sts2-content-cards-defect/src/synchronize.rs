// PORT-STATUS: done
//! `Synchronize` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Synchronize.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Synchronize : CardModel
// {
//     private const string _calculatedFocusKey = "CalculatedFocus";
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<FocusPower>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(0m),
//         new CalculationExtraVar(2m),
//         new CalculatedVar("CalculatedFocus").WithMultiplier((CardModel card, Creature? _) => (from orb in card.Owner.PlayerCombatState.OrbQueue.Orbs
//             group orb by orb.Id).Count())
//     });
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public Synchronize()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await PowerCmd.Apply<SynchronizePower>(choiceContext, Owner.Creature, ((CalculatedVar)DynamicVars["CalculatedFocus"]).Calculate(cardPlay.Target), Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         RemoveKeyword(CardKeyword.Exhaust);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Synchronize;

impl Hooks<CardUid> for Synchronize {}

impl CardBehavior for Synchronize {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let owner = cx.owner_creature(me);
        let amount = vars::calculate(cx.g, me, Var::CalculatedFocus, play.target);
        PowerCmd::apply(cx, PowerId::SynchronizePower, owner, amount, Some(owner), Some(me))?;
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
