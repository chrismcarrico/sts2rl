// PORT-STATUS: done
//! `Colossus` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Colossus.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Colossus : CardModel
// {
//     private const string _powerVarName = "Colossus";
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<VulnerablePower>());
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(5m, ValueProp.Move),
//         new DynamicVar("Colossus", 1m)
//     });
//     public Colossus()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         await PowerCmd.Apply<ColossusPower>(choiceContext, Owner.Creature, DynamicVars["Colossus"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Colossus;

impl Hooks<CardUid> for Colossus {}

impl CardBehavior for Colossus {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        PowerCmd::apply(cx, PowerId::ColossusPower, cx.owner_creature(me), cx.card(me).var(Var::Colossus), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
