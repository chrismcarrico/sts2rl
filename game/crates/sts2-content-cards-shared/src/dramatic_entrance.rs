// PORT-STATUS: done
//! `DramaticEntrance` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/DramaticEntrance.cs`
//
// Other overrides: ExtraRunAssetPaths, CanonicalKeywords, OnUpgrade, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class DramaticEntrance : CardModel
// {
//     public const string vfxPath = "vfx/vfx_dramatic_entrance_fullscreen";
//     protected override IEnumerable<string> ExtraRunAssetPaths => new _003C_003Ez__ReadOnlySingleElementList<string>(SceneHelper.GetScenePath("vfx/vfx_dramatic_entrance_fullscreen"));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(11m, ValueProp.Move));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlyArray<CardKeyword>(new CardKeyword[2]
//     {
//         CardKeyword.Exhaust,
//         CardKeyword.Innate
//     });
//     public DramaticEntrance()
//         : base(0, CardType.Attack, CardRarity.Uncommon, TargetType.AllEnemies)
//     {
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(4m);
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Attack", Owner.Character.AttackAnimDelay);
//         VfxCmd.PlayFullScreenInCombat("vfx/vfx_dramatic_entrance_fullscreen", Owner.Creature);
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).TargetingAllOpponents(CombatState)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DramaticEntrance;

impl Hooks<CardUid> for DramaticEntrance {}

impl CardBehavior for DramaticEntrance {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting_all_opponents(cx.g).execute(cx)?;
        Ok(())
    }
}
