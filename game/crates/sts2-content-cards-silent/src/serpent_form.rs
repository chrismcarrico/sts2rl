// PORT-STATUS: stub
//! `SerpentForm` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SerpentForm.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SerpentForm : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<SerpentFormPower>(4m));
//     public SerpentForm()
//         : base(3, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<SerpentFormPower>(choiceContext, Owner.Creature, DynamicVars["SerpentFormPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["SerpentFormPower"].UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SerpentForm;

impl Hooks<CardUid> for SerpentForm {}

impl CardBehavior for SerpentForm {
    fn ported(&self) -> bool {
        false
    }
}
