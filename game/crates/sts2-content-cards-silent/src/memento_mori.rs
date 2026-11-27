// PORT-STATUS: done
//! `MementoMori` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/MementoMori.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class MementoMori : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(9m),
//         new ExtraDamageVar(4m),
//         new CalculatedDamageVar(ValueProp.Move).WithMultiplier((CardModel card, Creature? _) => CombatManager.Instance.History.Entries.OfType<CardDiscardedEntry>().Count((CardDiscardedEntry e) => e.HappenedThisTurn(card.CombatState) && e.Card.Owner == card.Owner))
//     });
//     public MementoMori()
//         : base(1, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.CalculatedDamage).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.CalculationBase.UpgradeValueBy(2m);
//         DynamicVars.ExtraDamage.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MementoMori;

impl Hooks<CardUid> for MementoMori {}

impl CardBehavior for MementoMori {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack_calculated(me, Var::CalculatedDamage).from_card(me).targeting(cx.g, target).execute(cx)?;
        Ok(())
    }

    /// Cards discarded this turn (`CardDiscardedEntry`).
    fn calc_multiplier(&self, g: &Game, me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        // MP: `e.Card.Owner == card.Owner`
        let owner = g.owner(me);
        let n = g.history().iter().filter(|e| matches!(e.kind, HistoryKind::CardDiscarded { card } if g.card(card).owner == owner) && e.happened_this_turn(g)).count();
        Dec::from_i32(n as i32)
    }

}
