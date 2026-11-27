// PORT-STATUS: done
//! `Spite` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Spite.cs`
//
// Other overrides: ShouldGlowGoldInternal, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Spite : CardModel
// {
//     protected override bool ShouldGlowGoldInternal => LostHpThisTurn(Owner.Creature);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(5m, ValueProp.Move),
//         new RepeatVar(2)
//     });
//     public Spite()
//         : base(0, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         int hitCount = ((!LostHpThisTurn(Owner.Creature)) ? 1 : DynamicVars.Repeat.IntValue);
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(hitCount).FromCard(this)
//             .Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Repeat.UpgradeValueBy(1m);
//     }
//     private static bool LostHpThisTurn(Creature creature)
//     {
//         return CombatManager.Instance.History.Entries.OfType<DamageReceivedEntry>().Any((DamageReceivedEntry e) => e.HappenedThisTurn(creature.CombatState) && e.Receiver == creature && e.Result.UnblockedDamage > 0);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Spite;

/// `LostHpThisTurn(creature)`
fn lost_hp_this_turn(g: &Game, creature: CreatureId) -> bool {
    g.history().iter().any(|e| match &e.kind {
        HistoryKind::DamageReceived { result, .. } => e.happened_this_turn(g) && result.receiver == creature && result.unblocked_damage > 0,
        _ => false,
    })
}

impl Hooks<CardUid> for Spite {}

impl CardBehavior for Spite {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let hit_count = if !lost_hp_this_turn(cx.g, cx.owner_creature(me)) { 1 } else { cx.card(me).var_int(Var::Repeat) };
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(hit_count).from_card(me).targeting(cx.g, target).execute(cx)?;
        Ok(())
    }
}
