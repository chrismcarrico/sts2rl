// PORT-STATUS: done
//! `Uproar` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Uproar.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Uproar : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(6m, ValueProp.Move));
//     public Uproar()
//         : base(2, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).WithHitCount(2)
//             .Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         CardModel cardModel = PileType.Draw.GetPile(Owner).Cards.Where((CardModel c) => c.Type == CardType.Attack && !c.Keywords.Contains(CardKeyword.Unplayable)).ToList().StableShuffle(Owner.RunState.Rng.Shuffle)
//             .FirstOrDefault();
//         if (cardModel == null)
//         {
//             cardModel = PileType.Draw.GetPile(Owner).Cards.Where((CardModel c) => c.Type == CardType.Attack).ToList().StableShuffle(Owner.RunState.Rng.Shuffle)
//                 .FirstOrDefault();
//         }
//         if (cardModel != null)
//         {
//             await CardCmd.AutoPlay(choiceContext, cardModel, null);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Uproar;

impl Hooks<CardUid> for Uproar {}

impl CardBehavior for Uproar {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).with_hit_count(2).targeting(cx.g, target).execute(cx)?;
        let mut list: Vec<CardUid> =
            cx.pc(cx.owner(me)).draw.iter().copied().filter(|&c| cx.card(c).ty() == CardType::Attack && !card::has_keyword(cx.g, c, Keywords::UNPLAYABLE)).collect();
        CardPileCmd::stable_shuffle_cards(cx.g, &mut list, Stream::Shuffle);
        let mut card_model = list.first().copied();
        if card_model.is_none() {
            let mut list: Vec<CardUid> = cx.pc(cx.owner(me)).draw.iter().copied().filter(|&c| cx.card(c).ty() == CardType::Attack).collect();
            CardPileCmd::stable_shuffle_cards(cx.g, &mut list, Stream::Shuffle);
            card_model = list.first().copied();
        }
        if let Some(c) = card_model {
            CardCmd::auto_play(cx, c, None, AutoPlayType::Default, false)?;
        }
        Ok(())
    }
}
