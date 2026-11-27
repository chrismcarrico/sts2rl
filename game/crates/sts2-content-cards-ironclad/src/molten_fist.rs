// PORT-STATUS: done
//! `MoltenFist` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/MoltenFist.cs`
//
// Other overrides: ExtraRunAssetPaths, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class MoltenFist : CardModel
// {
//     private const string _moltenFistVfxPath = "vfx/vfx_molten_fist";
//     protected override IEnumerable<string> ExtraRunAssetPaths => new _003C_003Ez__ReadOnlySingleElementList<string>(SceneHelper.GetScenePath("vfx/vfx_molten_fist"));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(10m, ValueProp.Move));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<VulnerablePower>());
//     public MoltenFist()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_molten_fist", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//         int num = (cardPlay.Target.IsAlive ? cardPlay.Target.GetPowerAmount<VulnerablePower>() : 0);
//         if (num > 0)
//         {
//             await PowerCmd.Apply<VulnerablePower>(choiceContext, cardPlay.Target, num, Owner.Creature, this);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MoltenFist;

impl Hooks<CardUid> for MoltenFist {}

impl CardBehavior for MoltenFist {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        let num = if cx.is_alive(target) { cx.power_amount(target, PowerId::VulnerablePower) } else { 0 };
        if num > 0 {
            PowerCmd::apply(cx, PowerId::VulnerablePower, target, Dec::from_i32(num), Some(cx.owner_creature(me)), Some(me))?;
        }
        Ok(())
    }
}
