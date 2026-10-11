// PORT-STATUS: done
//! `ToricToughness` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/ToricToughness.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class ToricToughness : CardModel
// {
//     private const string _turnsKey = "Turns";
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("Turns", 2m),
//         new BlockVar(5m, ValueProp.Move)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public ToricToughness()
//         : base(2, CardType.Skill, CardRarity.Event, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         decimal blockAmount = await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         (await PowerCmd.Apply<ToricToughnessPower>(choiceContext, Owner.Creature, DynamicVars["Turns"].BaseValue, Owner.Creature, this))?.SetBlock(blockAmount);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ToricToughness;

/// `ToricToughnessPower.SetBlock(block)`: the power keeps its `Block` var in `data[0]`, in
/// 1/10000ths (`toric_toughness_power::BLOCK_X10000`), because the block gained can be fractional.
const TORIC_TOUGHNESS_POWER_BLOCK_X10000: usize = 0;

impl Hooks<CardUid> for ToricToughness {}

impl CardBehavior for ToricToughness {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let p = cx.player_creature();
        let block_amount = CreatureCmd::gain_block_var(cx, p, me, Var::Block, Some(play))?;
        let turns = cx.card(me).var(Var::Turns);
        let power = crate::helpers_cards_shared::apply_self(cx, me, PowerId::ToricToughnessPower, turns)?;
        if let Some(pw) = power {
            cx.power_mut(pw).data[TORIC_TOUGHNESS_POWER_BLOCK_X10000] = (block_amount * dec!(10000)).trunc_i32();
        }
        Ok(())
    }
}
