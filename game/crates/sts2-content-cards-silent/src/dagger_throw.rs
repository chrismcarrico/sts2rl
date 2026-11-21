// PORT-STATUS: done
//! `DaggerThrow` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/DaggerThrow.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class DaggerThrow : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(9m, ValueProp.Move));
//     public DaggerThrow()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithAttackerFx(() => NDaggerSprayFlurryVfx.Create(Owner.Creature, new Color("#b1ccca"), goingRight: true))
//             .WithHitVfxNode((Creature t) => NDaggerSprayImpactVfx.Create(t, new Color("#b1ccca"), goingRight: true))
//             .Execute(choiceContext);
//         await CardPileCmd.Draw(choiceContext, 1m, Owner);
//         CardModel cardModel = (await CardSelectCmd.FromHandForDiscard(choiceContext, Owner, new CardSelectorPrefs(CardSelectorPrefs.DiscardSelectionPrompt, 1), null, this)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             await CardCmd.Discard(choiceContext, cardModel);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DaggerThrow;

impl Hooks<CardUid> for DaggerThrow {}

impl CardBehavior for DaggerThrow {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        CardPileCmd::draw(cx, cx.owner(me), Dec::from_i32(1), false)?;
        let sel = CardSelectCmd::from_hand_for_discard(cx, cx.owner(me), Prefs::discard(1), None, ModelRef::Card(me))?;
        if let Some(&c) = sel.first() {
            CardCmd::discard(cx, c)?;
        }
        Ok(())
    }
}
