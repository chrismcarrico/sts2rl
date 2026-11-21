// PORT-STATUS: done
//! `DemonicShield` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/DemonicShield.cs`
//
// Other overrides: MultiplayerConstraint, GainsBlock, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class DemonicShield : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     public override bool GainsBlock => true;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[4]
//     {
//         new CalculationBaseVar(0m),
//         new HpLossVar(1m),
//         new CalculationExtraVar(1m),
//         new CalculatedBlockVar(ValueProp.Move).WithMultiplier((CardModel card, Creature? _) => card.Owner.Creature.Block)
//     });
//     public DemonicShield()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.AnyAlly)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         VfxCmd.PlayOnCreatureCenter(Owner.Creature, "vfx/vfx_bloody_impact");
//         await CreatureCmd.Damage(choiceContext, Owner.Creature, DynamicVars.HpLoss.BaseValue, ValueProp.Unblockable | ValueProp.Unpowered | ValueProp.Move, this);
//         await CreatureCmd.GainBlock(cardPlay.Target, DynamicVars.CalculatedBlock.Calculate(cardPlay.Target), DynamicVars.CalculatedBlock.Props, cardPlay);
//     }
//     protected override void OnUpgrade()
//     {
//         RemoveKeyword(CardKeyword.Exhaust);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DemonicShield;

// Multiplayer-only (`CardMultiplayerConstraint.MultiplayerOnly`, targets `AnyAlly`: a teammate).
impl Hooks<CardUid> for DemonicShield {}

impl CardBehavior for DemonicShield {
    /// `card.Owner.Creature.Block`
    fn calc_multiplier(&self, g: &Game, me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        Dec::from_i32(g.creature(g.owner_creature(me)).block)
    }

    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let owner = cx.owner_creature(me);
        let hp_loss = cx.card(me).var(Var::HpLoss);
        CreatureCmd::damage_one(cx, owner, hp_loss, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED | ValueProp::MOVE, Some(owner), Some(me))?;
        // The block is the owner's block after the HP loss, given to the targeted teammate.
        let amount = vars::calculate(cx.g, me, Var::CalculatedBlock, Some(target));
        let props = cx.card(me).var_def(Var::CalculatedBlock).props;
        CreatureCmd::gain_block(cx, target, amount, props, Some(play))?;
        Ok(())
    }
}
