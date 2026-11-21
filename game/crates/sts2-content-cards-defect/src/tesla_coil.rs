// PORT-STATUS: done
//! `TeslaCoil` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/TeslaCoil.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class TeslaCoil : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromOrb<LightningOrb>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(3m, ValueProp.Move));
//     public TeslaCoil()
//         : base(0, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         List<LightningOrb> list = Owner.PlayerCombatState.OrbQueue.Orbs.OfType<LightningOrb>().ToList();
//         foreach (LightningOrb lightningOrb in list)
//         {
//             await OrbCmd.Passive(choiceContext, lightningOrb, cardPlay.Target);
//             if (IsUpgraded)
//             {
//                 await OrbCmd.Passive(choiceContext, lightningOrb, cardPlay.Target);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TeslaCoil;

impl Hooks<CardUid> for TeslaCoil {}

impl CardBehavior for TeslaCoil {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        let list: Vec<OrbRef> = cx.pc(cx.owner(me)).orbs.iter().filter(|o| o.id == OrbId::LightningOrb).map(|o| o.uid).collect();
        for lightning_orb in list {
            OrbCmd::passive(cx, lightning_orb, Some(target))?;
            if cx.card(me).is_upgraded() {
                OrbCmd::passive(cx, lightning_orb, Some(target))?;
            }
        }
        Ok(())
    }
}
