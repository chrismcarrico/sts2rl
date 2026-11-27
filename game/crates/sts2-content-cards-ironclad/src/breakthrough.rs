// PORT-STATUS: done
//! `Breakthrough` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Breakthrough.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Breakthrough : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(9m, ValueProp.Move),
//         new HpLossVar(1m)
//     });
//     public Breakthrough()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         VfxCmd.PlayOnCreatureCenter(Owner.Creature, "vfx/vfx_bloody_impact");
//         await CreatureCmd.Damage(choiceContext, Owner.Creature, DynamicVars.HpLoss.BaseValue, ValueProp.Unblockable | ValueProp.Unpowered | ValueProp.Move, this);
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).TargetingAllOpponents(CombatState)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "heavy_attack.mp3")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Breakthrough;

impl Hooks<CardUid> for Breakthrough {}

impl CardBehavior for Breakthrough {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let hp_loss = cx.card(me).var(Var::HpLoss);
        CreatureCmd::damage_one(cx, cx.owner_creature(me), hp_loss, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED | ValueProp::MOVE, Some(cx.owner_creature(me)), Some(me))?;
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting_all_opponents(cx.g).execute(cx)?;
        Ok(())
    }
}
