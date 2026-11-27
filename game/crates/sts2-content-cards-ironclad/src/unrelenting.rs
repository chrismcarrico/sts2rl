// PORT-STATUS: done
//! `Unrelenting` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Unrelenting.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Unrelenting : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(14m, ValueProp.Move));
//     public Unrelenting()
//         : base(2, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithAttackerAnim(Ironclad.GetHeavyAnimIfApplicable(Owner.Character), Ironclad.GetHeavyAttackDelayIfApplicable(Owner.Character))
//             .WithHitFx("vfx/vfx_heavy_blunt", null, "heavy_attack.mp3")
//             .WithHitVfxSpawnedAtBase()
//             .Execute(choiceContext);
//         await PowerCmd.Apply<FreeAttackPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(6m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Unrelenting;

impl Hooks<CardUid> for Unrelenting {}

impl CardBehavior for Unrelenting {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        PowerCmd::apply(cx, PowerId::FreeAttackPower, cx.owner_creature(me), Dec::ONE, Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
