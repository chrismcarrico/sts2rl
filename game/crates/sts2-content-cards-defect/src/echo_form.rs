// PORT-STATUS: done
//! `EchoForm` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/EchoForm.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class EchoForm : CardModel
// {
//     private const string _echoFormKey = "EchoForm";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("EchoForm", 1m));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Ethereal);
//     public EchoForm()
//         : base(3, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<EchoFormPower>(choiceContext, Owner.Creature, DynamicVars["EchoForm"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         RemoveKeyword(CardKeyword.Ethereal);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EchoForm;

impl Hooks<CardUid> for EchoForm {}

impl CardBehavior for EchoForm {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let owner = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::EchoFormPower, owner, cx.card(me).var(Var::EchoForm), Some(owner), Some(me))?;
        Ok(())
    }
}
