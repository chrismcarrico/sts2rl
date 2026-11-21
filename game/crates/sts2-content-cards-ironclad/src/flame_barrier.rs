// PORT-STATUS: done
//! `FlameBarrier` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/FlameBarrier.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class FlameBarrier : CardModel
// {
//     private const string _damageBackKey = "DamageBack";
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(12m, ValueProp.Move),
//         new DynamicVar("DamageBack", 4m)
//     });
//     public FlameBarrier()
//         : base(2, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         NFireBurningVfx child = NFireBurningVfx.Create(Owner.Creature, 0.75f, goingRight: false);
//         NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(child);
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         await PowerCmd.Apply<FlameBarrierPower>(choiceContext, Owner.Creature, DynamicVars["DamageBack"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(4m);
//         DynamicVars["DamageBack"].UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FlameBarrier;

impl Hooks<CardUid> for FlameBarrier {}

impl CardBehavior for FlameBarrier {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        PowerCmd::apply(cx, PowerId::FlameBarrierPower, cx.owner_creature(me), cx.card(me).var(Var::DamageBack), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
