// PORT-STATUS: done
//! `Reave` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Reave.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Reave : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(9m, ValueProp.Move),
//         new CardsVar(1)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Soul>(IsUpgraded));
//     public Reave()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         IEnumerable<Soul> enumerable = Soul.Create(Owner, DynamicVars.Cards.IntValue, CombatState);
//         if (IsUpgraded)
//         {
//             foreach (Soul item in enumerable)
//             {
//                 CardCmd.Upgrade(item);
//             }
//         }
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.AddGeneratedCardsToCombat(enumerable, PileType.Draw, Owner, CardPilePosition.Random));
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Reave;

impl Hooks<CardUid> for Reave {}

impl CardBehavior for Reave {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        // `Soul.Create` returns a materialised `List`, so the upgrade loop and the add see the same cards.
        let souls = crate::helpers_necrobinder::soul_create(cx.g, cx.card(me).var_int(Var::Cards));
        if cx.card(me).is_upgraded() {
            for &item in &souls {
                CardCmd::upgrade(cx.g, item);
            }
        }
        CardPileCmd::add_generated_cards_to_combat(cx, &souls, PileType::Draw, true, CardPilePosition::Random)?;
        Ok(())
    }
}
