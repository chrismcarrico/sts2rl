// PORT-STATUS: done
//! `BoneShards` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BoneShards.cs`
//
// Other overrides: ShouldGlowRedInternal, GainsBlock, CanonicalTags, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BoneShards : CardModel
// {
//     protected override bool ShouldGlowRedInternal => Owner.IsOstyMissing;
//     public override bool GainsBlock => true;
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.OstyAttack };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new OstyDamageVar(9m, ValueProp.Move),
//         new BlockVar(9m, ValueProp.Move)
//     });
//     public BoneShards()
//         : base(1, CardType.Attack, CardRarity.Uncommon, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (!Osty.CheckMissingWithAnim(Owner))
//         {
//             await DamageCmd.Attack(DynamicVars.OstyDamage.BaseValue).FromOsty(Owner.Osty, this).TargetingAllOpponents(CombatState)
//                 .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//                 .Execute(choiceContext);
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//             if (Owner.IsOstyAlive)
//             {
//                 await CreatureCmd.Kill(Owner.Osty);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.OstyDamage.UpgradeValueBy(3m);
//         DynamicVars.Block.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BoneShards;

impl Hooks<CardUid> for BoneShards {}

impl CardBehavior for BoneShards {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        if cx.is_osty_alive_of(cx.owner(me)) {
            let osty = cx.osty_of(cx.owner(me)).expect("Owner.Osty");
            DamageCmd::attack(cx.card(me).var(Var::OstyDamage)).from_osty(osty, me).targeting_all_opponents(cx.g).execute(cx)?;
            CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
            if cx.is_osty_alive_of(cx.owner(me)) {
                let osty = cx.osty_of(cx.owner(me)).expect("Owner.Osty");
                CreatureCmd::kill(cx, osty, false)?;
            }
        }
        Ok(())
    }
}
