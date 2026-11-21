// PORT-STATUS: done
//! `SharedFate` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SharedFate.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SharedFate : CardModel
// {
//     private const string _enemyStrengthLossKey = "EnemyStrengthLoss";
//     private const string _playerStrengthLossKey = "PlayerStrengthLoss";
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("EnemyStrengthLoss", 2m),
//         new DynamicVar("PlayerStrengthLoss", 2m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public SharedFate()
//         : base(0, CardType.Skill, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await PowerCmd.Apply<StrengthPower>(choiceContext, Owner.Creature, -DynamicVars["PlayerStrengthLoss"].BaseValue, Owner.Creature, this);
//         await PowerCmd.Apply<StrengthPower>(choiceContext, cardPlay.Target, -DynamicVars["EnemyStrengthLoss"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["EnemyStrengthLoss"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SharedFate;

impl Hooks<CardUid> for SharedFate {}

impl CardBehavior for SharedFate {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        PowerCmd::apply(cx, PowerId::StrengthPower, cx.owner_creature(me), -cx.card(me).var(Var::PlayerStrengthLoss), Some(cx.owner_creature(me)), Some(me))?;
        PowerCmd::apply(cx, PowerId::StrengthPower, target, -cx.card(me).var(Var::EnemyStrengthLoss), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
