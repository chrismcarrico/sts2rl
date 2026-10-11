// PORT-STATUS: done
//! `Severance` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Severance.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Severance : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(13m, ValueProp.Move));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Soul>());
//     public Severance()
//         : base(2, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         List<Soul> souls = Soul.Create(Owner, 3, CombatState).ToList();
//         CardPileAddResult drawResult = await CardPileCmd.AddGeneratedCardToCombat(souls[0], PileType.Draw, Owner, CardPilePosition.Random);
//         CardPileAddResult discardResult = await CardPileCmd.AddGeneratedCardToCombat(souls[1], PileType.Discard, Owner);
//         await CardPileCmd.AddGeneratedCardToCombat(souls[2], PileType.Hand, Owner);
//         CardCmd.PreviewCardPileAdd(new _003C_003Ez__ReadOnlyArray<CardPileAddResult>(new CardPileAddResult[2] { drawResult, discardResult }));
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Severance;

impl Hooks<CardUid> for Severance {}

impl CardBehavior for Severance {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        let souls = crate::helpers_necrobinder::soul_create(cx.g, 3);
        CardPileCmd::add_generated_card_to_combat(cx, souls[0], PileType::Draw, true, CardPilePosition::Random)?;
        CardPileCmd::add_generated_card_to_combat(cx, souls[1], PileType::Discard, true, CardPilePosition::Bottom)?;
        CardPileCmd::add_generated_card_to_combat(cx, souls[2], PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(())
    }
}
