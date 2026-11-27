// PORT-STATUS: done
//! `Scrape` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Scrape.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Scrape : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(7m, ValueProp.Move),
//         new CardsVar(4)
//     });
//     public Scrape()
//         : base(1, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         IEnumerable<CardModel> cards = (await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.IntValue, Owner)).Where((CardModel c) => c.EnergyCost.GetWithModifiers(CostModifiers.Local) != 0 || c.EnergyCost.CostsX);
//         await CardCmd.Discard(choiceContext, cards);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Scrape;

impl Hooks<CardUid> for Scrape {}

impl CardBehavior for Scrape {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        let drawn = CardPileCmd::draw(cx, cx.owner(me), Dec::from_i32(cx.card(me).var_int(Var::Cards)), false)?;
        // LAZY: the `Where` runs when `CardCmd.Discard` enumerates it, i.e. right here.
        let cards: Vec<CardUid> = drawn.into_iter().filter(|&c| card::cost_with_modifiers(cx.g, c, true, false) != 0 || cx.card(c).cost.costs_x).collect();
        CardCmd::discard_many(cx, &cards)?;
        Ok(())
    }
}
