// PORT-STATUS: stub
//! `Scare` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Scare.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Scare : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<WeakPower>());
//     public Scare()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         foreach (Creature hittableEnemy in CombatState.HittableEnemies)
//         {
//             await PowerCmd.Apply<WeakPower>(choiceContext, hittableEnemy, 1m, Owner.Creature, this);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         RemoveKeyword(CardKeyword.Exhaust);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Scare;

impl Hooks<CardUid> for Scare {}

impl CardBehavior for Scare {
    fn ported(&self) -> bool {
        false
    }
}
