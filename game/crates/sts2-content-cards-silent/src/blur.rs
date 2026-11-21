// PORT-STATUS: done
//! `Blur` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Blur.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Blur : CardModel
// {
//     private const string _blurKey = "Blur";
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(5m, ValueProp.Move),
//         new DynamicVar("Blur", 1m)
//     });
//     public Blur()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         await PowerCmd.Apply<BlurPower>(choiceContext, Owner.Creature, DynamicVars["Blur"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Blur;

impl Hooks<CardUid> for Blur {}

impl CardBehavior for Blur {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        let p = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::BlurPower, p, cx.card(me).var(Var::Blur), Some(p), Some(me))?;
        Ok(())
    }
}
