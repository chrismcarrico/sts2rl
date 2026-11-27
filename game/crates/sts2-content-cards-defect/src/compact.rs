// PORT-STATUS: done
//! `Compact` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Compact.cs`
//
// Other overrides: GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Compact : CardModel
// {
//     public override bool GainsBlock => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[3]
//     {
//         HoverTipFactory.FromCard<Fuel>(IsUpgraded),
//         HoverTipFactory.Static(StaticHoverTip.Transform),
//         HoverTipFactory.ForEnergy(this)
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(6m, ValueProp.Move));
//     public Compact()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//         List<CardModel> list = PileType.Hand.GetPile(Owner).Cards.Where((CardModel c) => c != null && c.IsTransformable && c.Type == CardType.Status).ToList();
//         foreach (CardModel item in list)
//         {
//             CardModel cardModel = CombatState.CreateCard<Fuel>(Owner);
//             if (IsUpgraded)
//             {
//                 CardCmd.Upgrade(cardModel);
//             }
//             await CardCmd.Transform(item, cardModel);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Block.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Compact;

impl Hooks<CardUid> for Compact {}

impl CardBehavior for Compact {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        CreatureCmd::gain_block_var(cx, cx.owner_creature(me), me, Var::Block, Some(play))?;
        let list: Vec<CardUid> = cx.pc(cx.owner(me)).hand.iter().copied().filter(|&c| card::is_transformable(cx.g, c) && cx.card(c).ty() == CardType::Status).collect();
        for item in list {
            let card_model = combat::create_card(cx.g, cx.owner(me), CardId::Fuel);
            if cx.card(me).is_upgraded() {
                CardCmd::upgrade(cx.g, card_model);
            }
            CardCmd::transform(cx, item, card_model)?;
        }
        Ok(())
    }
}
