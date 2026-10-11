// PORT-STATUS: blocked
//! `CrimsonMantle` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/CrimsonMantle.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class CrimsonMantle : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<CrimsonMantlePower>(8m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public CrimsonMantle()
//         : base(1, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         NPowerUpVfx.CreateNormal(Owner.Creature);
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         (await PowerCmd.Apply<CrimsonMantlePower>(choiceContext, Owner.Creature, DynamicVars["CrimsonMantlePower"].BaseValue, Owner.Creature, this))?.IncrementSelfDamage();
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["CrimsonMantlePower"].UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CrimsonMantle;

impl Hooks<CardUid> for CrimsonMantle {}

impl CardBehavior for CrimsonMantle {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let _power = PowerCmd::apply(cx, PowerId::CrimsonMantlePower, cx.player_creature(), cx.card(me).var(Var::CrimsonMantlePower), Some(cx.player_creature()), Some(me))?;
        // BLOCKED(core): power-increment-self-damage. C#: `power?.IncrementSelfDamage()`
        // (`CrimsonMantlePower.DynamicVars["SelfDamage"].BaseValue++`); a method on another content class.
        // Until then the power's self-damage stays 0.
        Ok(())
    }

    fn ported(&self) -> bool {
        false
    }
}
