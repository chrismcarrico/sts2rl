// PORT-STATUS: done
//! `Eidolon` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Eidolon.cs`
//
// Other overrides: ShouldGlowGoldInternal, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Eidolon : CardModel
// {
//     private const int _intangibleThreshold = 9;
//     protected override bool ShouldGlowGoldInternal
//     {
//         get
//         {
//             PlayerCombatState? playerCombatState = Owner.PlayerCombatState;
//             if (playerCombatState == null)
//             {
//                 return false;
//             }
//             return playerCombatState.Hand.Cards.Count > 9;
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromKeyword(CardKeyword.Exhaust),
//         HoverTipFactory.FromPower<IntangiblePower>()
//     });
//     public Eidolon()
//         : base(2, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         List<CardModel> list = Owner.PlayerCombatState.Hand.Cards.ToList();
//         int exhaustedCount = 0;
//         foreach (CardModel item in list)
//         {
//             await CardCmd.Exhaust(choiceContext, item);
//             exhaustedCount++;
//         }
//         if (exhaustedCount >= 9)
//         {
//             await PowerCmd.Apply<IntangiblePower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Eidolon;

/// `_intangibleThreshold`
const INTANGIBLE_THRESHOLD: i32 = 9;

impl Hooks<CardUid> for Eidolon {}

impl CardBehavior for Eidolon {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let list: Vec<CardUid> = cx.pc(cx.owner(me)).hand.clone();
        let mut exhausted_count = 0;
        for item in list {
            CardCmd::exhaust(cx, item, false)?;
            exhausted_count += 1;
        }
        if exhausted_count >= INTANGIBLE_THRESHOLD {
            PowerCmd::apply(cx, PowerId::IntangiblePower, cx.owner_creature(me), Dec::ONE, Some(cx.owner_creature(me)), Some(me))?;
        }
        Ok(())
    }
}
