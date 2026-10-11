// PORT-STATUS: stub
//! `Monologue` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Monologue.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Monologue : CardModel
// {
//     private const string _powerKey = "Power";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Power", 1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public Monologue()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         MonologuePower monologuePower = await PowerCmd.Apply<MonologuePower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//         if (monologuePower != null)
//         {
//             monologuePower.DynamicVars.Strength.BaseValue = DynamicVars["Power"].BaseValue;
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Retain);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Monologue;

impl Hooks<CardUid> for Monologue {}

impl CardBehavior for Monologue {
    fn ported(&self) -> bool {
        false
    }
}
