// PORT-STATUS: done
//! `Eradicate` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Eradicate.cs`
//
// Other overrides: HasEnergyCostX, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Eradicate : CardModel
// {
//     protected override bool HasEnergyCostX => true;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Retain);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(11m, ValueProp.Move));
//     public Eradicate()
//         : base(0, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(ResolveEnergyXValue()).FromCard(this)
//             .Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Eradicate;

impl Hooks<CardUid> for Eradicate {}

impl CardBehavior for Eradicate {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let hits = card::resolve_energy_x_value(cx.g, me);
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(hits).from_card(me).targeting(cx.g, target).execute(cx)?;
        Ok(())
    }
}
