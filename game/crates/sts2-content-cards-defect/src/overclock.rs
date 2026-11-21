// PORT-STATUS: done
//! `Overclock` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Overclock.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Overclock : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Burn>());
//     public Overclock()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         NFireBurningVfx child = NFireBurningVfx.Create(Owner.Creature, 1f, goingRight: false);
//         NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(child);
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//         CardModel card = CombatState.CreateCard<Burn>(Owner);
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.AddGeneratedCardToCombat(card, PileType.Discard, Owner));
//         await Cmd.Wait(0.5f);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Overclock;

impl Hooks<CardUid> for Overclock {}

impl CardBehavior for Overclock {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        let card = combat::create_card(cx.g, cx.owner(me), CardId::Burn);
        CardPileCmd::add_generated_card_to_combat(cx, card, PileType::Discard, true, CardPilePosition::Bottom)?;
        Ok(())
    }
}
