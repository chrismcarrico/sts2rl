// PORT-STATUS: done
//! `Panache` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Panache.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Panache : CardModel
// {
//     private const string _powerKey = "PanacheDamage";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("PanacheDamage", 10m));
//     public Panache()
//         : base(0, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<PanachePower>(choiceContext, Owner.Creature, DynamicVars["PanacheDamage"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["PanacheDamage"].UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Panache;

impl Hooks<CardUid> for Panache {}

impl CardBehavior for Panache {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let amount = cx.card(me).var(Var::PanacheDamage);
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::PanachePower, amount)?;
        Ok(())
    }
}
