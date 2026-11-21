// PORT-STATUS: done
//! `PiercingWail` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/PiercingWail.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class PiercingWail : CardModel
// {
//     private const string _strengthLossKey = "StrengthLoss";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("StrengthLoss", 6m));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public PiercingWail()
//         : base(1, CardType.Skill, CardRarity.Common, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         foreach (Creature hittableEnemy in CombatState.HittableEnemies)
//         {
//             await PowerCmd.Apply<PiercingWailPower>(choiceContext, hittableEnemy, DynamicVars["StrengthLoss"].BaseValue, Owner.Creature, this);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["StrengthLoss"].UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PiercingWail;

impl Hooks<CardUid> for PiercingWail {}

impl CardBehavior for PiercingWail {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        for enemy in cx.hittable_enemies() {
            PowerCmd::apply(cx, PowerId::PiercingWailPower, enemy, cx.card(me).var(Var::StrengthLoss), Some(cx.owner_creature(me)), Some(me))?;
        }
        Ok(())
    }
}
