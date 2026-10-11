// PORT-STATUS: done
//! `Stratagem` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Stratagem.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Stratagem : CardModel
// {
//     public Stratagem()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<StratagemPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Stratagem;

impl Hooks<CardUid> for Stratagem {}

impl CardBehavior for Stratagem {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::StratagemPower, Dec::ONE)?;
        Ok(())
    }
}
