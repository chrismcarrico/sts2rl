// PORT-STATUS: done
//! `TagTeam` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/TagTeam.cs`
//
// Other overrides: MultiplayerConstraint, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class TagTeam : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(11m, ValueProp.Move));
//     public TagTeam()
//         : base(2, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         await PowerCmd.Apply<TagTeamPower>(choiceContext, cardPlay.Target, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TagTeam;

impl Hooks<CardUid> for TagTeam {}

// Multiplayer only (`MultiplayerConstraint`): cannot appear in single player; ported literally.
impl CardBehavior for TagTeam {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        crate::helpers_cards_shared::attack_target(cx, me, play)?;
        PowerCmd::apply(cx, PowerId::TagTeamPower, target, Dec::ONE, Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
