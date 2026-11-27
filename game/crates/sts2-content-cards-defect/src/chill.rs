// PORT-STATUS: done
//! `Chill` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Chill.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Chill : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<FrostOrb>()
//     });
//     public Chill()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         IReadOnlyList<Creature> hittableEnemies = CombatState.HittableEnemies;
//         foreach (Creature item in hittableEnemies)
//         {
//             _ = item;
//             await OrbCmd.Channel<FrostOrb>(choiceContext, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         RemoveKeyword(CardKeyword.Exhaust);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Chill;

impl Hooks<CardUid> for Chill {}

impl CardBehavior for Chill {
    fn on_play(&self, cx: &mut Cx, _me: CardUid, _play: &CardPlay) -> R {
        let hittable_enemies = cx.hittable_enemies();
        for _item in hittable_enemies {
            OrbCmd::channel(cx, cx.owner(_me), OrbId::FrostOrb)?;
        }
        Ok(())
    }
}
