// PORT-STATUS: done
//! `Catastrophe` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Catastrophe.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Catastrophe : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     public Catastrophe()
//         : base(2, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         for (int i = 0; i < DynamicVars.Cards.IntValue; i++)
//         {
//             CardModel cardModel = PileType.Draw.GetPile(Owner).Cards.Where((CardModel c) => !c.Keywords.Contains(CardKeyword.Unplayable)).ToList().StableShuffle(Owner.RunState.Rng.Shuffle)
//                 .FirstOrDefault();
//             if (cardModel == null)
//             {
//                 cardModel = PileType.Draw.GetPile(Owner).Cards.ToList().StableShuffle(Owner.RunState.Rng.Shuffle).FirstOrDefault();
//             }
//             if (cardModel != null)
//             {
//                 await CardCmd.AutoPlay(choiceContext, cardModel, null);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Catastrophe;

impl Hooks<CardUid> for Catastrophe {}

impl CardBehavior for Catastrophe {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let mut i = 0;
        while i < cx.card(me).var_int(Var::Cards) {
            let mut playable: Vec<CardUid> =
                cx.pc(cx.owner(me)).draw.iter().copied().filter(|&c| !card::has_keyword(cx.g, c, Keywords::UNPLAYABLE)).collect();
            CardPileCmd::stable_shuffle_cards(cx.g, &mut playable, Stream::Shuffle);
            let mut card_model = playable.first().copied();
            if card_model.is_none() {
                let mut all: Vec<CardUid> = cx.pc(cx.owner(me)).draw.clone();
                CardPileCmd::stable_shuffle_cards(cx.g, &mut all, Stream::Shuffle);
                card_model = all.first().copied();
            }
            if let Some(c) = card_model {
                CardCmd::auto_play(cx, c, None, AutoPlayType::Default, false)?;
            }
            i += 1;
        }
        Ok(())
    }
}
