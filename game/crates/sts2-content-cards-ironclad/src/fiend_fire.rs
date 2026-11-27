// PORT-STATUS: done
//! `FiendFire` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/FiendFire.cs`
//
// Other overrides: CanonicalKeywords, ExtraRunAssetPaths, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class FiendFire : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(7m, ValueProp.Move));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<string> ExtraRunAssetPaths => NGroundFireVfx.AssetPaths;
//     public FiendFire()
//         : base(2, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         List<CardModel> list = PileType.Hand.GetPile(Owner).Cards.ToList();
//         int cardCount = list.Count;
//         foreach (CardModel item in list)
//         {
//             await CardCmd.Exhaust(choiceContext, item);
//         }
//         float scale = 0.8f;
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(cardCount).FromCard(this)
//             .Targeting(cardPlay.Target)
//             .BeforeDamage(() =>
//             {
//                 NGroundFireVfx nGroundFireVfx = NGroundFireVfx.Create(cardPlay.Target);
//                 if (nGroundFireVfx == null)
//                 {
//                     return Task.CompletedTask;
//                 }
//                 SfxCmd.Play("event:/sfx/characters/attack_fire");
//                 nGroundFireVfx.Scale = Vector2.One * scale;
//                 NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(nGroundFireVfx);
//                 scale += 0.1f;
//                 return Task.CompletedTask;
//             })
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FiendFire;

impl Hooks<CardUid> for FiendFire {}

impl CardBehavior for FiendFire {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let list = cx.pc(cx.owner(me)).hand.clone();
        let card_count = list.len() as i32;
        for item in list {
            CardCmd::exhaust(cx, item, false)?;
        }
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(card_count).from_card(me).targeting(cx.g, target).execute(cx)?;
        Ok(())
    }
}
