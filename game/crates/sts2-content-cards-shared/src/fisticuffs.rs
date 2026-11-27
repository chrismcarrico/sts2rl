// PORT-STATUS: done
//! `Fisticuffs` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Fisticuffs.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Fisticuffs : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(7m, ValueProp.Move));
//     public Fisticuffs()
//         : base(1, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         AttackCommand attackCommand = await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         await CreatureCmd.GainBlock(Owner.Creature, attackCommand.Results.SelectMany((List<DamageResult> r) => r).Sum((DamageResult r) => r.TotalDamage + r.OverkillDamage), ValueProp.Move, cardPlay);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Fisticuffs;

impl Hooks<CardUid> for Fisticuffs {}

impl CardBehavior for Fisticuffs {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let attack_command = crate::helpers_cards_shared::attack_target(cx, me, play)?;
        let sum: i32 = attack_command.all_results().map(|r| r.total_damage() + r.overkill_damage).sum();
        let p = cx.owner_creature(me);
        CreatureCmd::gain_block(cx, p, Dec::from_i32(sum), ValueProp::MOVE, Some(play))?;
        Ok(())
    }
}
