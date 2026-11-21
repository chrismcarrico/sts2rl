// PORT-STATUS: done
//! `Corruption` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Corruption.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Corruption : CardModel
// {
//     private const string _powerVarName = "Power";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Power", 1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     public Corruption()
//         : base(3, CardType.Power, CardRarity.Ancient, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         NPowerUpVfx.CreateNormal(Owner.Creature);
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<CorruptionPower>(choiceContext, Owner.Creature, DynamicVars["Power"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Corruption;

impl Hooks<CardUid> for Corruption {}

impl CardBehavior for Corruption {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PowerCmd::apply(cx, PowerId::CorruptionPower, cx.owner_creature(me), cx.card(me).var(Var::Power), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
