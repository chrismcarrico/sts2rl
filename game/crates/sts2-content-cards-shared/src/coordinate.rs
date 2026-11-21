// PORT-STATUS: done
//! `Coordinate` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Coordinate.cs`
//
// Other overrides: MultiplayerConstraint, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Coordinate : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<StrengthPower>(5m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public Coordinate()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.AnyAlly)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         decimal baseValue = DynamicVars.Strength.BaseValue;
//         await PowerCmd.Apply<CoordinatePower>(choiceContext, cardPlay.Target, baseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Strength.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Coordinate;

impl Hooks<CardUid> for Coordinate {}

// Multiplayer only (`MultiplayerConstraint`): cannot appear in single player; ported literally.
impl CardBehavior for Coordinate {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let base_value = cx.card(me).var(Var::StrengthPower);
        PowerCmd::apply(cx, PowerId::CoordinatePower, target, base_value, Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
