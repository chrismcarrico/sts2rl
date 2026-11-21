// PORT-STATUS: done
//! `Tempest` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Tempest.cs`
//
// Other overrides: HasEnergyCostX, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Tempest : CardModel
// {
//     protected override bool HasEnergyCostX => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<LightningOrb>()
//     });
//     public Tempest()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         int numOfOrbs = ResolveEnergyXValue();
//         if (IsUpgraded)
//         {
//             numOfOrbs++;
//         }
//         for (int i = 0; i < numOfOrbs; i++)
//         {
//             await OrbCmd.Channel<LightningOrb>(choiceContext, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Tempest;

impl Hooks<CardUid> for Tempest {}

impl CardBehavior for Tempest {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let mut num_of_orbs = card::resolve_energy_x_value(cx.g, me);
        if cx.card(me).is_upgraded() {
            num_of_orbs += 1;
        }
        for _ in 0..num_of_orbs {
            OrbCmd::channel(cx, cx.owner(me), OrbId::LightningOrb)?;
        }
        Ok(())
    }
}
