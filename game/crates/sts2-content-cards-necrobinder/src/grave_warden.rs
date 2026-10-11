// PORT-STATUS: done
//! `GraveWarden` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/GraveWarden.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class GraveWarden : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(8m, ValueProp.Move),
//         new CardsVar(1)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Soul>());
//     public GraveWarden()
//         : base(1, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.AddGeneratedCardsToCombat(Soul.Create(Owner, DynamicVars.Cards.IntValue, CombatState), PileType.Draw, Owner, CardPilePosition.Random));
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GraveWarden;

impl Hooks<CardUid> for GraveWarden {}

impl CardBehavior for GraveWarden {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.player_creature(), me, Var::Block, Some(play))?;
        let cards = crate::helpers_necrobinder::soul_create(cx.g, cx.card(me).var_int(Var::Cards));
        CardPileCmd::add_generated_cards_to_combat(cx, &cards, PileType::Draw, true, CardPilePosition::Random)?;
        Ok(())
    }
}
