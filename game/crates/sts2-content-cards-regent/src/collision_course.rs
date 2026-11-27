// PORT-STATUS: done
//! `CollisionCourse` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/CollisionCourse.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class CollisionCourse : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Debris>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(11m, ValueProp.Move));
//     public CollisionCourse()
//         : base(0, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//         await CardPileCmd.AddGeneratedCardToCombat(CombatState.CreateCard<Debris>(Owner), PileType.Hand, Owner);
//         await Cmd.Wait(0.5f);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::attack_target;

pub struct CollisionCourse;

impl Hooks<CardUid> for CollisionCourse {}

impl CardBehavior for CollisionCourse {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        attack_target(cx, me, play)?;
        let debris = combat::create_card(cx.g, cx.owner(me), CardId::Debris);
        CardPileCmd::add_generated_card_to_combat(cx, debris, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(())
    }
}
