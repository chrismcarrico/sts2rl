// PORT-STATUS: done
//! `CloakAndDagger` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/CloakAndDagger.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class CloakAndDagger : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(6m, ValueProp.Move),
//         new CardsVar(1)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Shiv>());
//     public CloakAndDagger()
//         : base(1, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         for (int i = 0; i < DynamicVars.Cards.IntValue; i++)
//         {
//             await Shiv.CreateInHand(Owner, CombatState);
//             await Cmd.Wait(0.25f);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CloakAndDagger;

impl Hooks<CardUid> for CloakAndDagger {}

impl CardBehavior for CloakAndDagger {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        for _ in 0..cx.card(me).var_int(Var::Cards) {
            shared::shiv::create_one_in_hand(cx, cx.owner(me))?;
        }
        Ok(())
    }
}
