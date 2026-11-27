// PORT-STATUS: done
//! `Slimed` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Slimed.cs`
//
// Other overrides: MaxUpgradeLevel, CanonicalKeywords, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Slimed : CardModel
// {
//     public override int MaxUpgradeLevel => 0;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public Slimed()
//         : base(1, CardType.Status, CardRarity.Status, TargetType.None)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         NGoopyImpactVfx nGoopyImpactVfx = NGoopyImpactVfx.Create(Owner.Creature);
//         if (nGoopyImpactVfx != null)
//         {
//             NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(nGoopyImpactVfx);
//         }
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Slimed;

impl Hooks<CardUid> for Slimed {}

impl CardBehavior for Slimed {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        Ok(())
    }
}
