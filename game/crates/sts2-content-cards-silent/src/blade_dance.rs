// PORT-STATUS: done
//! `BladeDance` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BladeDance.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BladeDance : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Shiv>());
//     public BladeDance()
//         : base(1, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         for (int i = 0; i < DynamicVars.Cards.IntValue; i++)
//         {
//             await Shiv.CreateInHand(Owner, CombatState);
//             await Cmd.Wait(0.1f);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BladeDance;

impl Hooks<CardUid> for BladeDance {}

impl CardBehavior for BladeDance {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        for _ in 0..cx.card(me).var_int(Var::Cards) {
            shared::shiv::create_one_in_hand(cx, cx.owner(me))?;
        }
        Ok(())
    }
}
