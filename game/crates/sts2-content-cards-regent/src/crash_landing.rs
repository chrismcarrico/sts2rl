// PORT-STATUS: done
//! `CrashLanding` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/CrashLanding.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class CrashLanding : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Debris>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(21m, ValueProp.Move));
//     public CrashLanding()
//         : base(1, CardType.Attack, CardRarity.Rare, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).TargetingAllOpponents(CombatState)
//             .WithHitFx("vfx/vfx_heavy_blunt", null, "heavy_attack.mp3")
//             .WithHitVfxSpawnedAtBase()
//             .Execute(choiceContext);
//         int num = CardPile.MaxCardsInHand - CardPile.GetCards(Owner, PileType.Hand).Count();
//         List<CardModel> list = new List<CardModel>();
//         for (int i = 0; i < num; i++)
//         {
//             list.Add(CombatState.CreateCard<Debris>(Owner));
//         }
//         await CardPileCmd.AddGeneratedCardsToCombat(list, PileType.Hand, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CrashLanding;

impl Hooks<CardUid> for CrashLanding {}

impl CardBehavior for CrashLanding {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting_all_opponents(cx.g).execute(cx)?;
        let num = MAX_CARDS_IN_HAND as i32 - cx.pc(cx.owner(me)).hand.len() as i32;
        let mut list = Vec::new();
        for _ in 0..num {
            list.push(combat::create_card(cx.g, cx.owner(me), CardId::Debris));
        }
        CardPileCmd::add_generated_cards_to_combat(cx, &list, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(())
    }
}
