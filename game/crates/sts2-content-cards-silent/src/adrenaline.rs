// PORT-STATUS: stub
//! `Adrenaline` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Adrenaline.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Adrenaline : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new EnergyVar(1),
//         new CardsVar(2)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public Adrenaline()
//         : base(0, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (LocalContext.IsMe(Owner))
//         {
//             VfxCmd.PlayFullScreenInCombat("vfx/vfx_adrenaline", Owner.Creature);
//         }
//         await PlayerCmd.GainEnergy(DynamicVars.Energy.IntValue, Owner);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Energy.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Adrenaline;

impl Hooks<CardUid> for Adrenaline {}

impl CardBehavior for Adrenaline {
    fn ported(&self) -> bool {
        false
    }
}
