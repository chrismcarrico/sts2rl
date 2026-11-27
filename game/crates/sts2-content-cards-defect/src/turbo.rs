// PORT-STATUS: done
//! `Turbo` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Turbo.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Turbo : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(2));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         EnergyHoverTip,
//         HoverTipFactory.FromCard<Void>()
//     });
//     public Turbo()
//         : base(0, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PlayerCmd.GainEnergy(DynamicVars.Energy.IntValue, Owner);
//         CardModel card = CombatState.CreateCard<Void>(Owner);
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.AddGeneratedCardToCombat(card, PileType.Discard, Owner));
//         await Cmd.Wait(0.5f);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Energy.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Turbo;

impl Hooks<CardUid> for Turbo {}

impl CardBehavior for Turbo {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let energy = Dec::from_i32(cx.card(me).var_int(Var::Energy));
        PlayerCmd::gain_energy(cx, cx.owner(me), energy)?;
        let card = combat::create_card(cx.g, cx.owner(me), CardId::Void);
        CardPileCmd::add_generated_card_to_combat(cx, card, PileType::Discard, true, CardPilePosition::Bottom)?;
        Ok(())
    }
}
