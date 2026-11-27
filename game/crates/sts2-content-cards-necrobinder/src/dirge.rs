// PORT-STATUS: done
//! `Dirge` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Dirge.cs`
//
// Other overrides: HasEnergyCostX, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Dirge : CardModel
// {
//     protected override bool HasEnergyCostX => true;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new SummonVar(3m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.SummonDynamic, DynamicVars.Summon),
//         HoverTipFactory.FromCard<Soul>(IsUpgraded)
//     });
//     public Dirge()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         int xValue = ResolveEnergyXValue();
//         for (int i = 0; i < xValue; i++)
//         {
//             await OstyCmd.Summon(choiceContext, Owner, DynamicVars.Summon.BaseValue, this);
//         }
//         List<Soul> list = Soul.Create(Owner, xValue, CombatState).ToList();
//         if (IsUpgraded)
//         {
//             foreach (Soul item in list)
//             {
//                 CardCmd.Upgrade(item);
//             }
//         }
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.AddGeneratedCardsToCombat(list, PileType.Draw, Owner, CardPilePosition.Random));
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Summon.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Dirge;

impl Hooks<CardUid> for Dirge {}

impl CardBehavior for Dirge {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let x_value = card::resolve_energy_x_value(cx.g, me);
        for _ in 0..x_value {
            OstyCmd::summon(cx, cx.owner(me), cx.card(me).var(Var::Summon), Some(ModelRef::Card(me)))?;
        }
        let list = shared::soul::create(cx.g, cx.owner(me), x_value);
        if cx.card(me).is_upgraded() {
            for &item in &list {
                CardCmd::upgrade(cx.g, item);
            }
        }
        CardPileCmd::add_generated_cards_to_combat(cx, &list, PileType::Draw, true, CardPilePosition::Random)?;
        Ok(())
    }
}
