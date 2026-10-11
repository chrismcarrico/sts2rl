// PORT-STATUS: done
//! `Mayhem` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Mayhem.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Mayhem : CardModel
// {
//     public Mayhem()
//         : base(2, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<MayhemPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Mayhem;

impl Hooks<CardUid> for Mayhem {}

impl CardBehavior for Mayhem {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::MayhemPower, Dec::ONE)?;
        Ok(())
    }
}
