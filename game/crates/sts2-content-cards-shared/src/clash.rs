// PORT-STATUS: done
//! `Clash` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Clash.cs`
//
// Other overrides: VisualCardPool, IsPlayable, ShouldGlowGoldInternal, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Clash : CardModel
// {
//     public override CardPoolModel VisualCardPool => ModelDb.CardPool<IroncladCardPool>();
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(14m, ValueProp.Move));
//     protected override bool IsPlayable => CardPile.GetCards(Owner, PileType.Hand).All((CardModel c) => c.Type == CardType.Attack);
//     protected override bool ShouldGlowGoldInternal => IsPlayable;
//     public Clash()
//         : base(0, CardType.Attack, CardRarity.Event, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Clash;

impl Hooks<CardUid> for Clash {}

impl CardBehavior for Clash {
    fn is_playable(&self, g: &Game, _me: CardUid) -> bool {
        g.combat().pcs[0].hand.iter().all(|&c| g.card(c).ty() == CardType::Attack)
    }
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        crate::helpers_cards_shared::attack_target(cx, me, play)?;
        Ok(())
    }
}
