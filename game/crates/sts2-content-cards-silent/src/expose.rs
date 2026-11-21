// PORT-STATUS: done
//! `Expose` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Expose.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Expose : CardModel
// {
//     private const string _powerKey = "Power";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Power", 2m));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[3]
//     {
//         HoverTipFactory.FromPower<VulnerablePower>(),
//         HoverTipFactory.FromPower<ArtifactPower>(),
//         HoverTipFactory.Static(StaticHoverTip.Block)
//     });
//     public Expose()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         VfxCmd.PlayOnCreatureCenter(Owner.Creature, "vfx/vfx_flying_slash");
//         int amount = DynamicVars["Power"].IntValue;
//         await CreatureCmd.LoseBlock(cardPlay.Target, cardPlay.Target.Block);
//         if (cardPlay.Target.HasPower<ArtifactPower>())
//         {
//             await PowerCmd.Remove<ArtifactPower>(cardPlay.Target);
//         }
//         await PowerCmd.Apply<VulnerablePower>(choiceContext, cardPlay.Target, amount, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["Power"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Expose;

impl Hooks<CardUid> for Expose {}

impl CardBehavior for Expose {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");

        let amount = cx.card(me).var_int(Var::Power);
        let block = Dec::from_i32(cx.creature(target).block);
        CreatureCmd::lose_block(cx, target, block)?;
        if cx.has_power(target, PowerId::ArtifactPower) {
            PowerCmd::remove_by_id(cx, target, PowerId::ArtifactPower)?;
        }
        PowerCmd::apply(cx, PowerId::VulnerablePower, target, Dec::from_i32(amount), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
