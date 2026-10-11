// PORT-STATUS: done
//! `CaptureSpirit` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/CaptureSpirit.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class CaptureSpirit : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(3m, ValueProp.Unblockable | ValueProp.Unpowered | ValueProp.Move),
//         new CardsVar(3)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Soul>());
//     public CaptureSpirit()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await CreatureCmd.Damage(choiceContext, cardPlay.Target, DynamicVars.Damage, this);
//         List<Soul> cards = Soul.Create(Owner, DynamicVars.Cards.IntValue, CombatState).ToList();
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.AddGeneratedCardsToCombat(cards, PileType.Draw, Owner, CardPilePosition.Random));
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(1m);
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CaptureSpirit;

impl Hooks<CardUid> for CaptureSpirit {}

impl CardBehavior for CaptureSpirit {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        // `CreatureCmd.Damage(ctx, target, DynamicVars.Damage, this)`: the var's own props (Unblockable | Unpowered | Move).
        let (amount, props) = (cx.card(me).var(Var::Damage), cx.card(me).var_def(Var::Damage).props);
        CreatureCmd::damage_one(cx, target, amount, props, Some(cx.player_creature()), Some(me))?;
        let cards = crate::helpers_necrobinder::soul_create(cx.g, cx.card(me).var_int(Var::Cards));
        CardPileCmd::add_generated_cards_to_combat(cx, &cards, PileType::Draw, true, CardPilePosition::Random)?;
        Ok(())
    }
}
