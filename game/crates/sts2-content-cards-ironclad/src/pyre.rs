// PORT-STATUS: done
//! `Pyre` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Pyre.cs`
//
// Other overrides: OnPlay, OnEnqueuePlayVfx, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Pyre : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public Pyre()
//         : base(2, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<PyrePower>(choiceContext, Owner.Creature, DynamicVars.Energy.BaseValue, Owner.Creature, this);
//     }
//     public override async Task OnEnqueuePlayVfx(Creature? target)
//     {
//         NFireBurningVfx child = NFireBurningVfx.Create(Owner.Creature, 1f, goingRight: false);
//         NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(child);
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Energy.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Pyre;

impl Hooks<CardUid> for Pyre {}

impl CardBehavior for Pyre {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PowerCmd::apply(cx, PowerId::PyrePower, cx.owner_creature(me), cx.card(me).var(Var::Energy), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
