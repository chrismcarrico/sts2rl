// PORT-STATUS: done
//! `Sneaky` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Sneaky.cs`
//
// Other overrides: CanonicalKeywords, MultiplayerConstraint, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Sneaky : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Sly);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<SneakyPower>(1m));
//     public Sneaky()
//         : base(2, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<SneakyPower>(choiceContext, Owner.Creature, DynamicVars["SneakyPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["SneakyPower"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Sneaky;

impl Hooks<CardUid> for Sneaky {}

impl CardBehavior for Sneaky {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        // Multiplayer only (`MultiplayerConstraint`); ported literally.
        let p = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::SneakyPower, p, cx.card(me).var(Var::SneakyPower), Some(p), Some(me))?;
        Ok(())
    }
}
