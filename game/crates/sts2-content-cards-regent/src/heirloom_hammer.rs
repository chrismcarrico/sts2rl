// PORT-STATUS: done
//! `HeirloomHammer` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/HeirloomHammer.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class HeirloomHammer : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(20m, ValueProp.Move),
//         new RepeatVar(1)
//     });
//     public HeirloomHammer()
//         : base(2, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//         CardModel selection = (await CardSelectCmd.FromHand(prefs: new CardSelectorPrefs(SelectionScreenPrompt, 1), context: choiceContext, player: Owner, filter: (CardModel c) => c.VisualCardPool.IsColorless, source: this)).FirstOrDefault();
//         if (selection != null)
//         {
//             for (int i = 0; i < DynamicVars.Repeat.IntValue; i++)
//             {
//                 CardModel card = selection.CreateClone();
//                 await CardPileCmd.AddGeneratedCardToCombat(card, PileType.Hand, Owner);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::attack_target;

pub struct HeirloomHammer;

impl Hooks<CardUid> for HeirloomHammer {}

impl CardBehavior for HeirloomHammer {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        attack_target(cx, me, play)?;
        // `c.VisualCardPool.IsColorless`
        let filter = |g: &Game, c: CardUid| g.card(c).def().visual_pool.is_some_and(|p| p.is_colorless());
        let sel = CardSelectCmd::from_hand(cx, cx.owner(me), Prefs::source(1), Some(&filter), ModelRef::Card(me))?;
        if let Some(&selection) = sel.first() {
            let mut i = 0;
            while i < cx.card(me).var_int(Var::Repeat) {
                let card = card::create_clone(cx.g, selection);
                CardPileCmd::add_generated_card_to_combat(cx, card, PileType::Hand, true, CardPilePosition::Bottom)?;
                i += 1;
            }
        }
        Ok(())
    }
}
