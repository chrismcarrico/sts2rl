// PORT-STATUS: done
//! `Rebound` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Rebound.cs`
//
// Other overrides: VisualCardPool, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Rebound : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(9m, ValueProp.Move));
//     public override CardPoolModel VisualCardPool => ModelDb.CardPool<DefectCardPool>();
//     public Rebound()
//         : base(1, CardType.Attack, CardRarity.Event, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         await PowerCmd.Apply<ReboundPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Rebound;

impl Hooks<CardUid> for Rebound {}

impl CardBehavior for Rebound {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        crate::helpers_cards_shared::attack_target(cx, me, play)?;
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::ReboundPower, Dec::ONE)?;
        Ok(())
    }
}
