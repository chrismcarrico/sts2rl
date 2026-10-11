// PORT-STATUS: stub
//! `Ftl` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Ftl.cs`
//
// Other overrides: ShouldGlowGoldInternal, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Ftl : CardModel
// {
//     private const string _playMaxKey = "PlayMax";
//     protected override bool ShouldGlowGoldInternal => CanDrawCard;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new DamageVar(5m, ValueProp.Move),
//         new IntVar("PlayMax", 3m),
//         new CardsVar(1)
//     });
//     private bool CanDrawCard
//     {
//         get
//         {
//             int num = CombatManager.Instance.History.CardPlaysFinished.Count((CardPlayFinishedEntry e) => e.HappenedThisTurn(CombatState) && e.CardPlay.Card.Owner == Owner);
//             return num < DynamicVars["PlayMax"].IntValue;
//         }
//     }
//     public Ftl()
//         : base(0, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         if (CanDrawCard)
//         {
//             await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(1m);
//         DynamicVars["PlayMax"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Ftl;

impl Hooks<CardUid> for Ftl {}

impl CardBehavior for Ftl {
    fn ported(&self) -> bool {
        false
    }
}
