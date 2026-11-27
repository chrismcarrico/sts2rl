// PORT-STATUS: done
//! `Hellraiser` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Hellraiser.cs`
//
// Other overrides: ExtraRunAssetPaths, OnPlay, OnEnqueuePlayVfx, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Hellraiser : CardModel
// {
//     protected override IEnumerable<string> ExtraRunAssetPaths => NHellraiserVfx.AssetPaths;
//     public Hellraiser()
//         : base(2, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<HellraiserPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     public override async Task OnEnqueuePlayVfx(Creature? target)
//     {
//         NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(NHellraiserVfx.Create(Owner.Creature));
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Hellraiser;

impl Hooks<CardUid> for Hellraiser {}

impl CardBehavior for Hellraiser {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PowerCmd::apply(cx, PowerId::HellraiserPower, cx.owner_creature(me), Dec::ONE, Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
