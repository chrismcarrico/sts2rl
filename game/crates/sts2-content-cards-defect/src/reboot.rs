// PORT-STATUS: done
//! `Reboot` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Reboot.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Reboot : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(4));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public Reboot()
//         : base(0, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         foreach (CardModel item in PileType.Hand.GetPile(Owner).Cards.ToList())
//         {
//             await CardPileCmd.Add(item, PileType.Draw);
//         }
//         await CardPileCmd.Shuffle(choiceContext, Owner);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Reboot;

impl Hooks<CardUid> for Reboot {}

impl CardBehavior for Reboot {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        for item in cx.pc(cx.owner(me)).hand.clone() {
            CardPileCmd::add_to(cx, item, PileType::Draw)?;
        }
        CardPileCmd::shuffle(cx, cx.owner(me))?;
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        Ok(())
    }
}
