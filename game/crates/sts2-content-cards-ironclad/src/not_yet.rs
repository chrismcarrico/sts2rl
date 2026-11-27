// PORT-STATUS: done
//! `NotYet` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/NotYet.cs`
//
// Other overrides: CanBeGeneratedInCombat, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class NotYet : CardModel
// {
//     public override bool CanBeGeneratedInCombat => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HealVar(10m));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public NotYet()
//         : base(2, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await CreatureCmd.Heal(Owner.Creature, DynamicVars.Heal.BaseValue);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Heal.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NotYet;

impl Hooks<CardUid> for NotYet {}

impl CardBehavior for NotYet {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        CreatureCmd::heal(cx, cx.owner_creature(me), cx.card(me).var(Var::Heal))?;
        Ok(())
    }
}
