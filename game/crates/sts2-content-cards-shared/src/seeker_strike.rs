// PORT-STATUS: done
//! `SeekerStrike` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SeekerStrike.cs`
//
// Other overrides: CanonicalTags, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SeekerStrike : CardModel
// {
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.Strike };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(9m, ValueProp.Move),
//         new CardsVar(3)
//     });
//     public SeekerStrike()
//         : base(1, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         IEnumerable<CardModel> cardOptions = PileType.Draw.GetPile(Owner).Cards.ToList().StableShuffle(Owner.RunState.Rng.CombatCardSelection).Take(DynamicVars.Cards.IntValue);
//         CardModel cardModel = (await CardSelectCmd.FromCombatPile(choiceContext, PileType.Draw.GetPile(Owner), Owner, new CardSelectorPrefs(SelectionScreenPrompt, 1), (CardModel c) => cardOptions.Contains(c))).FirstOrDefault();
//         if (cardModel != null)
//         {
//             await CardPileCmd.Add(cardModel, PileType.Hand);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SeekerStrike;

impl Hooks<CardUid> for SeekerStrike {}

impl CardBehavior for SeekerStrike {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        crate::helpers_cards_shared::attack_target(cx, me, play)?;
        let mut card_options: Vec<CardUid> = cx.pc(cx.owner(me)).draw.clone();
        CardPileCmd::stable_shuffle_cards(cx.g, &mut card_options, Stream::CombatCardSelection);
        // LAZY: `.Take(n)` is enumerated inside the selection filter; the shuffled list does not change in between.
        card_options.truncate(cx.card(me).var_int(Var::Cards).max(0) as usize);
        let filter = |_g: &Game, c: CardUid| card_options.contains(&c);
        let card_model = CardSelectCmd::from_combat_pile(cx, cx.owner(me), PileType::Draw, Prefs::source(1), Some(&filter))?.first().copied();
        if let Some(c) = card_model {
            CardPileCmd::add_to(cx, c, PileType::Hand)?;
        }
        Ok(())
    }
}
