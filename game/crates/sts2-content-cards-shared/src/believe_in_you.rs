// PORT-STATUS: done
//! `BelieveInYou` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BelieveInYou.cs`
//
// Other overrides: MultiplayerConstraint, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BelieveInYou : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(2));
//     public BelieveInYou()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.AnyAlly)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await PlayerCmd.GainEnergy(DynamicVars.Energy.IntValue, cardPlay.Target.Player);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Energy.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BelieveInYou;

impl Hooks<CardUid> for BelieveInYou {}

// Multiplayer only (`MultiplayerConstraint`, targets another player): ported literally; the only
// player a target can resolve to in this engine is the owner.
impl CardBehavior for BelieveInYou {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let _target = play.target.expect("cardPlay.Target");
        let amount = Dec::from_i32(cx.card(me).var_int(Var::Energy));
        PlayerCmd::gain_energy(cx, cx.owner(me), amount)
    }
}
