// PORT-STATUS: done
//! `BloodWall` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BloodWall.cs`
//
// Other overrides: ExtraRunAssetPaths, GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BloodWall : CardModel
// {
//     private const string _bloodWallVfxPath = "vfx/vfx_blood_wall";
//     private const string _bloodWallSfx = "event:/sfx/characters/ironclad/ironclad_bloodwall";
//     protected override IEnumerable<string> ExtraRunAssetPaths => new _003C_003Ez__ReadOnlySingleElementList<string>(SceneHelper.GetScenePath("vfx/vfx_blood_wall"));
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new HpLossVar(2m),
//         new BlockVar(16m, ValueProp.Move)
//     });
//     public BloodWall()
//         : base(2, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         VfxCmd.PlayOnCreatureCenter(Owner.Creature, "vfx/vfx_bloody_impact");
//         await CreatureCmd.Damage(choiceContext, Owner.Creature, DynamicVars.HpLoss.BaseValue, ValueProp.Unblockable | ValueProp.Unpowered | ValueProp.Move, this);
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         SfxCmd.Play("event:/sfx/characters/ironclad/ironclad_bloodwall");
//         VfxCmd.PlayOnCreature(Owner.Creature, "vfx/vfx_blood_wall");
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BloodWall;

impl Hooks<CardUid> for BloodWall {}

impl CardBehavior for BloodWall {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let hp_loss = cx.card(me).var(Var::HpLoss);
        CreatureCmd::damage_one(cx, cx.owner_creature(me), hp_loss, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED | ValueProp::MOVE, Some(cx.owner_creature(me)), Some(me))?;
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        Ok(())
    }
}
