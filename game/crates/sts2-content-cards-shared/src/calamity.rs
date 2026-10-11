// PORT-STATUS: done
//! `Calamity` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Calamity.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Calamity : CardModel
// {
//     public Calamity()
//         : base(3, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<CalamityPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Calamity;

impl Hooks<CardUid> for Calamity {}

impl CardBehavior for Calamity {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::CalamityPower, Dec::ONE)?;
        Ok(())
    }
}
