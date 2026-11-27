// PORT-STATUS: done
//! `Hemokinesis` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Hemokinesis.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Hemokinesis : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new HpLossVar(2m),
//         new DamageVar(15m, ValueProp.Move)
//     });
//     public Hemokinesis()
//         : base(1, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.Damage(choiceContext, Owner.Creature, DynamicVars.HpLoss.BaseValue, ValueProp.Unblockable | ValueProp.Unpowered | ValueProp.Move, this);
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_bloody_impact")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Hemokinesis;

impl Hooks<CardUid> for Hemokinesis {}

impl CardBehavior for Hemokinesis {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let hp_loss = cx.card(me).var(Var::HpLoss);
        CreatureCmd::damage_one(cx, cx.owner_creature(me), hp_loss, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED | ValueProp::MOVE, Some(cx.owner_creature(me)), Some(me))?;
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        Ok(())
    }
}
