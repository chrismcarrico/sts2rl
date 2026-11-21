// PORT-STATUS: done
//! `GunkUp` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/GunkUp.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class GunkUp : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Slimed>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(4m, ValueProp.Move),
//         new RepeatVar(3)
//     });
//     public GunkUp()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(DynamicVars.Repeat.IntValue).FromCard(this)
//             .Targeting(cardPlay.Target)
//             .WithHitFx(null, null, "blunt_attack.mp3")
//             .WithHitVfxNode(NGoopyImpactVfx.Create)
//             .Execute(choiceContext);
//         CardModel card = CombatState.CreateCard<Slimed>(Owner);
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.AddGeneratedCardToCombat(card, PileType.Discard, Owner));
//         await Cmd.Wait(0.5f);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GunkUp;

impl Hooks<CardUid> for GunkUp {}

impl CardBehavior for GunkUp {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(cx.card(me).var_int(Var::Repeat)).from_card(me).targeting(cx.g, target).execute(cx)?;
        let card = combat::create_card(cx.g, cx.owner(me), CardId::Slimed);
        CardPileCmd::add_generated_card_to_combat(cx, card, PileType::Discard, true, CardPilePosition::Bottom)?;
        Ok(())
    }
}
