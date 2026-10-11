// PORT-STATUS: done
//! `Debris` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Debris.cs`
//
// Other overrides: MaxUpgradeLevel, CanonicalKeywords, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Debris : CardModel
// {
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public Debris()
//         : base(1, CardType.Status, CardRarity.Status, TargetType.None)
//     {
//     }
//     protected override Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Debris;

impl Hooks<CardUid> for Debris {}

impl CardBehavior for Debris {
    /// `OnPlay` does nothing (the card only exhausts).
    fn on_play(&self, _cx: &mut Cx, _me: CardUid, _play: &CardPlay) -> R {
        Ok(())
    }
}
