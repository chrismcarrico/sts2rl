// PORT-STATUS: done
//! `Sunder` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Sunder.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Sunder : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(24m, ValueProp.Move),
//         new EnergyVar(3)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public Sunder()
//         : base(3, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         if ((await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash", null, "slash_attack.mp3")
//             .Execute(choiceContext)).Results.SelectMany((List<DamageResult> r) => r).Any((DamageResult r) => r.WasTargetKilled))
//         {
//             await PlayerCmd.GainEnergy(DynamicVars.Energy.IntValue, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(8m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Sunder;

impl Hooks<CardUid> for Sunder {}

impl CardBehavior for Sunder {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let attack = DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        if attack.all_results().any(|r| r.was_target_killed) {
            let energy = Dec::from_i32(cx.card(me).var_int(Var::Energy));
            PlayerCmd::gain_energy(cx, cx.owner(me), energy)?;
        }
        Ok(())
    }
}
