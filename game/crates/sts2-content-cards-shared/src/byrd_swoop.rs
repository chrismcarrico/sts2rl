// PORT-STATUS: done
//! `ByrdSwoop` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/ByrdSwoop.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class ByrdSwoop : CardModel
// {
//     public const string attackSfx = "event:/sfx/byrdpip/byrdpip_attack";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(14m, ValueProp.Move));
//     public ByrdSwoop()
//         : base(0, CardType.Attack, CardRarity.Event, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithAttackerAnim("Attack", Owner.Character.AttackAnimDelay, Owner.PlayerCombatState.GetPet<Byrdpip>())
//             .WithHitFx("vfx/vfx_attack_slash", "event:/sfx/byrdpip/byrdpip_attack")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ByrdSwoop;

impl Hooks<CardUid> for ByrdSwoop {}

impl CardBehavior for ByrdSwoop {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        // `.WithAttackerAnim(.., GetPet<Byrdpip>())` only picks which creature animates.
        crate::helpers_cards_shared::attack_target(cx, me, play)?;
        Ok(())
    }
}
