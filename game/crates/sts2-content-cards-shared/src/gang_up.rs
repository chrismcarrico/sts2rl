// PORT-STATUS: done
//! `GangUp` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/GangUp.cs`
//
// Other overrides: MultiplayerConstraint, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class GangUp : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(5m),
//         new ExtraDamageVar(5m),
//         new CalculatedDamageVar(ValueProp.Move).WithMultiplier((CardModel card, Creature? target) => CombatManager.Instance.History.Entries.OfType<DamageReceivedEntry>().Count((DamageReceivedEntry e) => e.Receiver == target && e.Result.Props.IsPoweredAttack() && e.HappenedThisTurn(card.CombatState) && e.Dealer != null && e.Dealer != card.Owner.Creature && e.Dealer.Side == card.Owner.Creature.Side))
//     });
//     public GangUp()
//         : base(1, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.CalculatedDamage).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.ExtraDamage.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GangUp;

impl Hooks<CardUid> for GangUp {}

// Multiplayer only (`MultiplayerConstraint`): extra damage per powered attack a teammate (any other
// creature on the owner's side) landed on the target this turn.
impl CardBehavior for GangUp {
    fn calc_multiplier(&self, g: &Game, me: CardUid, _key: Var, target: Option<CreatureId>) -> Dec {
        // `e.Dealer != card.Owner.Creature && e.Dealer.Side == card.Owner.Creature.Side`
        let owner = g.owner_creature(me);
        let n = g
            .history()
            .iter()
            .filter(|e| match &e.kind {
                HistoryKind::DamageReceived { result, dealer, .. } => {
                    Some(result.receiver) == target
                        && result.props.is_powered_attack()
                        && e.happened_this_turn(g)
                        && dealer.is_some_and(|d| d != owner && g.creature(d).side == g.creature(owner).side)
                }
                _ => false,
            })
            .count();
        Dec::from_i32(n as i32)
    }
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack_calculated(me, Var::CalculatedDamage).from_card(me).targeting(cx.g, target).execute(cx)?;
        Ok(())
    }
}
