// PORT-STATUS: done
//! `BulkUp` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BulkUp.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BulkUp : CardModel
// {
//     private const string _orbSlotVar = "OrbSlots";
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<StrengthPower>(),
//         HoverTipFactory.FromPower<DexterityPower>()
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new DynamicVar("OrbSlots", 1m),
//         new PowerVar<StrengthPower>(2m),
//         new PowerVar<DexterityPower>(2m)
//     });
//     public BulkUp()
//         : base(2, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         OrbCmd.RemoveSlots(Owner, DynamicVars["OrbSlots"].IntValue);
//         await PowerCmd.Apply<StrengthPower>(choiceContext, Owner.Creature, DynamicVars.Strength.BaseValue, Owner.Creature, this);
//         await PowerCmd.Apply<DexterityPower>(choiceContext, Owner.Creature, DynamicVars.Dexterity.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Strength.UpgradeValueBy(1m);
//         DynamicVars.Dexterity.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BulkUp;

impl Hooks<CardUid> for BulkUp {}

impl CardBehavior for BulkUp {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let owner = cx.owner_creature(me);
        let slots = cx.card(me).var_int(Var::OrbSlots);
        OrbCmd::remove_slots(cx, cx.owner(me), slots);
        PowerCmd::apply(cx, PowerId::StrengthPower, owner, cx.card(me).var(Var::StrengthPower), Some(owner), Some(me))?;
        PowerCmd::apply(cx, PowerId::DexterityPower, owner, cx.card(me).var(Var::DexterityPower), Some(owner), Some(me))?;
        Ok(())
    }
}
