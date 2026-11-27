// PORT-STATUS: done
//! `Cascade` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Cascade.cs`
//
// Other overrides: HasEnergyCostX, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Cascade : CardModel
// {
//     protected override bool HasEnergyCostX => true;
//     public Cascade()
//         : base(-1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         int num = ResolveEnergyXValue();
//         if (IsUpgraded)
//         {
//             num++;
//         }
//         await CardPileCmd.AutoPlayFromDrawPile(choiceContext, Owner, num, CardPilePosition.Top, forceExhaust: false);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Cascade;

impl Hooks<CardUid> for Cascade {}

impl CardBehavior for Cascade {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let mut num = card::resolve_energy_x_value(cx.g, me);
        if cx.card(me).is_upgraded() {
            num += 1;
        }
        CardPileCmd::auto_play_from_draw_pile(cx, cx.owner(me), num, CardPilePosition::Top, false)?;
        Ok(())
    }
}
